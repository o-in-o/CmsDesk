use super::support::{Model, run};
use crate::{
    language,
    vm::{Control, RunOptions, Vm},
};
use std::path::Path;

#[test]
fn expressions_and_flow() {
    assert_eq!(
        run(
            "PRINT(\"https://пример/\",(2+3)*4,-2*3,#F12)\nIF(1 AND (2!=3))\nPRINT(\"ok\")\nEND_IF"
        )
        .unwrap(),
        ["https://пример/20-6123", "ok"]
    );
    assert_eq!(run("FOR($i=3,$i>0,-1)\nIF($i=2)\nPRINT(\"x\")\nELSE\nPRINT($i)\nEND_IF\nEND_CYC\nSWITCH(3)\nCASE(2)\nPRINT(0)\nCASE(3)\nPRINT(3)\nDEFAULT\nPRINT(0)\nEND_SWITCH\nGOTO(end)\nPRINT(0)\nend:").unwrap(),["3","x","1","3"]);
}
#[test]
fn bounded_and_located_errors() {
    let too_deep = format!("PRINT({}1{})", "(".repeat(3000), ")".repeat(3000));
    assert!(run(&too_deep).unwrap_err().contains("64"));
    assert!(
        run("SUB(f)\nf()\nEND_SUB\nf()")
            .unwrap_err()
            .contains("128")
    );
    assert!(
        run("IF(0)\nUNKNOWN()\nEND_IF")
            .unwrap_err()
            .contains("test.cms(2)")
    );
    assert!(run("$a[-1]=1").unwrap_err().contains("array index"));
}

#[test]
fn step_executes_one_instruction_and_reports_variables() {
    use std::{sync::mpsc, thread, time::Duration};

    let script =
        language::compile("$x=1\nWAITMS($_XMOUSE)\nPRINT(2)", Path::new("test.cms")).unwrap();
    let control = Control::default();
    let (observed, pause) = mpsc::channel();
    control.set(1);
    let (mouse_read, waiting) = mpsc::channel();
    thread::scope(|scope| {
        let run = scope.spawn(|| {
            let model = Model {
                position: (30_000, 0),
                mouse_read: Some(mouse_read),
                debug: Some(observed),
                ..Model::default()
            };
            let mut vm = Vm::new(&script, model, Default::default(), &control);
            let result = vm.run(RunOptions::default()).unwrap();
            (result, vm.host.log)
        });
        let next = || pause.recv_timeout(Duration::from_secs(2));
        let initial = (next(), next());
        control.step();
        let step = (next(), next());
        control.set(0);
        let started_wait = waiting.recv_timeout(Duration::from_secs(2));
        control.set(1);
        let waiting = (next(), next());
        control.set(2);
        let (result, log) = run.join().unwrap();
        assert_eq!(initial.0.unwrap(), "");
        assert_eq!(initial.1.unwrap(), "");
        assert_eq!(step.0.unwrap(), "$X = 1\n");
        assert_eq!(step.1.unwrap(), "1\ttest.cms");
        started_wait.unwrap();
        assert_eq!(waiting.0.unwrap(), "$X = 1\n");
        assert_eq!(waiting.1.unwrap(), "2\ttest.cms");
        assert!(result.stopped);
        assert!(log.is_empty());
    });
}
#[test]
fn functions_and_references() {
    assert_eq!(run("SUB(step,$x)\nINC($x)\nARRPUSH($a,$x)\nEND_SUB\nDEFINE($x,2)\nstep($x)\nPRINT($x,ARRSIZE($a),ARRPOP($a))\nSETVAR(\"derived\",3)\nPRINT(GETVAR(\"derived\"))").unwrap(),["213","3"]);
    assert!(
        run("WNDGETINFO(1,1,$b,$c,$d)")
            .unwrap_err()
            .contains("variable name")
    );
}

#[test]
fn thread_subroutines_are_local() {
    let source = concat!(
        "SUB(helper)\nPRINT(\"main\")\nEND_SUB\n",
        "THREAD(first,0)\n",
        "SUB(helper,$value)\nPRINT($value)\nEND_SUB\n",
        "SUB(local)\nhelper(\"first\")\nEND_SUB\n",
        "GOSUB(local)\nSETTHREAD(first,0)\nEND_THREAD\n",
        "THREAD(second,0)\n",
        "SUB(helper)\nPRINT(\"second\")\nEND_SUB\n",
        "helper()\nSETTHREAD(second,0)\nEND_THREAD\n",
        "helper()\nSETTHREAD(first,1)\nSETTHREAD(second,1)\nWAITMS(50)"
    );
    assert_eq!(run(source).unwrap(), ["main", "first", "second"]);
    for source in [
        "THREAD(t,0)\nSUB(local)\nEND_SUB\nEND_THREAD\nlocal()",
        "SUB(global)\nEND_SUB\nTHREAD(t,0)\nglobal()\nEND_THREAD",
        "THREAD(a,0)\nSUB(local)\nEND_SUB\nEND_THREAD\nTHREAD(b,0)\nGOSUB(local)\nEND_THREAD",
    ] {
        assert!(run(source).unwrap_err().contains("Unknown command"));
    }
}

#[test]
fn logical_threads_and_switch_default() {
    assert_eq!(
        run("THREAD(t,0)\nINC($n)\nWAITMS(100)\nEND_THREAD\nSETTHREAD(t,1)\nWAITMS(10)\nPRINT($n)")
            .unwrap(),
        ["1"]
    );
    assert_eq!(
        run("SWITCH(9)\nCASE(2)\nPRINT(0)\nDEFAULT\nPRINT(1)\nEND_SWITCH").unwrap(),
        ["1"]
    );
}

#[test]
fn measured_vm_loop() {
    let s = language::compile(
        "FOR($i=0,$i<500000)\nINC($x)\nEND_CYC",
        Path::new("speed.cms"),
    )
    .unwrap();
    let c = Control::default();
    let mut vm = Vm::new(&s, Model::default(), std::env::temp_dir(), &c);
    let start = std::time::Instant::now();
    let result = vm
        .run(RunOptions {
            repeats: 1,
            ..RunOptions::default()
        })
        .unwrap();
    assert_eq!(vm.get(s.index["$X"]).unwrap().integer().unwrap(), 500000);
    println!(
        "{} instructions in {:.2}ms",
        result.steps,
        start.elapsed().as_secs_f64() * 1000.0
    );
}
