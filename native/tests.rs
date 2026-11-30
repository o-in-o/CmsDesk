use crate::{
    language::{self, Result, Value},
    vm::{Argument, Control, Effect, Host, RunOptions, Vm},
};
use std::path::Path;
#[derive(Default)]
struct Model {
    log: Vec<String>,
    position: (i32, i32),
    finds: usize,
    actions: Vec<String>,
    mouse_read: Option<std::sync::mpsc::Sender<()>>,
    debug: Option<std::sync::mpsc::Sender<String>>,
}
impl Host for Model {
    fn system(&mut self, n: &str) -> Result<Value> {
        match n {
            "$_XMOUSE" => {
                if let Some(read) = self.mouse_read.take() {
                    let _ = read.send(());
                }
                Ok(Value::Number(f64::from(self.position.0)))
            }
            "$_YMOUSE" => Ok(Value::Number(f64::from(self.position.1))),
            _ => Err(n.into()),
        }
    }
    fn notice(&mut self, kind: &str, text: &str) {
        if kind == "log" {
            self.log.push(text.into());
        }
        if matches!(kind, "variables" | "paused")
            && let Some(debug) = &self.debug
        {
            let _ = debug.send(text.into());
        }
    }
    fn call(&mut self, n: &str, args: &[Argument], _: &Path, control: &Control) -> Result<Effect> {
        self.actions.push(n.into());
        let integer = |i: usize| args[i].value()?.integer();
        match n {
            "WNDFIND" => {
                self.finds += 1;
                if self.finds == 2 {
                    control.set(2);
                    return Ok(Effect::default());
                }
                return Ok(Effect::value(Value::Number(321.0)));
            }
            "WNDGETINFO" => {
                let outputs = [100.0, 100.0, 800.0, 600.0]
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| Ok((args[i + 1].slot()?, Value::Number(v))))
                    .collect::<Result<_>>()?;
                return Ok(Effect {
                    outputs,
                    ..Effect::default()
                });
            }
            "MOVE" => self.position = (integer(0)?, integer(1)?),
            "MOVER" => {
                self.position.0 += integer(0)?;
                self.position.1 += integer(1)?;
            }
            "WNDSTATE" | "WNDBUMP" => (),
            _ => return Err(n.into()),
        }
        Ok(Effect::default())
    }
}
fn run(text: &str) -> Result<Vec<String>> {
    let s = language::compile(text, Path::new("test.cms"))?;
    let c = Control::default();
    let mut m = Vm::new(&s, Model::default(), std::env::temp_dir(), &c);
    m.run(RunOptions {
        repeats: 1,
        max_steps: 1_000_000,
        ..RunOptions::default()
    })?;
    Ok(m.host.log)
}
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

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cmsdesk-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn script_files_and_circular_import() {
    let tmp = Scratch::new("files");
    let lib = tmp.0.join("library.cms");
    std::fs::write(
        &lib,
        b"// Windows-1251\nPRINT(\"\xCF\xF0\xE8\xE2\xE5\xF2\", $_line)",
    )
    .unwrap();
    let c = Control::default();
    let script=language::compile("#include \"library.cms\"\nINIWRITE(\"a.ini\",\"цвет\",\"синий\")\nTFWRITE(\"lines\",\"a\")\nTFWRITE(\"lines\",\"b\",1)\nPRINT(INIREAD(\"a.ini\",\"цвет\"),TFREAD(\"lines\",1),TFCOUNT(\"lines\"),STRMD5(\"abc\"))",
        &tmp.0.join("test.cms")).unwrap();
    let mut vm = Vm::new(&script, Model::default(), tmp.0.clone(), &c);
    vm.run(RunOptions {
        repeats: 1,
        ..RunOptions::default()
    })
    .unwrap();
    assert_eq!(
        vm.host.log,
        ["Привет2", "синийb2900150983CD24FB0D6963F7D28E17F72"]
    );
    std::fs::write(&lib, b"#include \"library.cms\"").unwrap();
    assert!(
        language::compile("#include \"library.cms\"", &tmp.0.join("test.cms"))
            .unwrap_err()
            .contains("include cycle")
    );
    assert_eq!(std::fs::read_dir(&tmp.0).unwrap().count(), 3);
}

#[test]
fn pixel_search_bmp_and_jpeg() {
    use crate::{screen::Frame, win::Rect};
    let tmp = Scratch::new("image");
    let area = Rect {
        right: 2,
        bottom: 1,
        ..Rect::default()
    };
    let frame = Frame::new(area).unwrap();
    let mut bytes = frame.bmp(area).unwrap();
    bytes[54..57].copy_from_slice(&[0, 0, 255]);
    bytes[57..60].copy_from_slice(&[255, 0, 0]);
    std::fs::write(tmp.0.join("image.bmp"), &bytes).unwrap();
    let mut frame = Frame::load_bmp(&tmp.0.join("image.bmp")).unwrap();
    let c = Control::default();
    let arg = |n| Argument::Value(Value::Number(n));
    let test = frame
        .command("PXL", &[arg(0.0), arg(0.0)], &tmp.0, &c)
        .unwrap();
    assert_eq!(test.value.integer().unwrap(), 255);
    let test = frame
        .command(
            "IF_PIXEL_IN",
            &[arg(0.0), arg(0.0), arg(1.0), arg(0.0), arg(16711680.0)],
            &tmp.0,
            &c,
        )
        .unwrap();
    assert_eq!(test.matched, Some((1, 0)));
    let needle = || Argument::Value(Value::text("image.bmp".into()).unwrap());
    let test = frame
        .command(
            "IF_PICTURE_IN",
            &[arg(0.0), arg(0.0), arg(1.0), arg(0.0), needle()],
            &tmp.0,
            &c,
        )
        .unwrap();
    assert_eq!(test.matched, Some((0, 0)));
    frame
        .command(
            "PXLREPLACE",
            &[arg(0.0), arg(0.0), arg(0.0), arg(0.0), arg(255.0), arg(1.0)],
            &tmp.0,
            &c,
        )
        .unwrap();
    let test = frame
        .command(
            "IF_PICTURE_IN",
            &[arg(0.0), arg(0.0), arg(1.0), arg(0.0), needle(), arg(255.0)],
            &tmp.0,
            &c,
        )
        .unwrap();
    assert_eq!(test.matched, Some((0, 0)));
    assert!(
        frame
            .command("PXL", &[arg(-1.0), arg(0.0)], &tmp.0, &c)
            .is_err()
    );
    let jpeg = tmp.0.join("test.jpg");
    crate::image::save_jpeg(&jpeg, &bytes).unwrap();
    assert_eq!(&std::fs::read(jpeg).unwrap()[..2], &[0xff, 0xd8]);
}

#[test]
fn win32_script_messages_keep_only_latest() {
    use crate::{desktop::Desktop, messages, win};
    use std::ptr::{null, null_mut};

    unsafe extern "system" fn window_proc(
        hwnd: win::Handle,
        message: u32,
        w: usize,
        l: isize,
    ) -> isize {
        messages::handle(message, w, l)
            .unwrap_or_else(|| unsafe { win::DefWindowProcW(hwnd, message, w, l) })
    }

    let name = win::wide("CmsDeskMailboxTest");
    let module = unsafe { win::GetModuleHandleW(null()) };
    let class = win::WndClass {
        style: 0,
        procedure: window_proc,
        class_extra: 0,
        window_extra: 0,
        module,
        icon: 0,
        cursor: 0,
        background: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    assert_ne!(unsafe { win::RegisterClassW(&class) }, 0);
    let window = unsafe {
        win::CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            module,
            null_mut(),
        )
    };
    assert_ne!(window, 0);
    unsafe { win::SendMessageW(window, 1024, 888, 888) };
    assert_eq!(messages::read(window).unwrap(), [0.0; 3]);

    messages::set_active(true);
    let (finished, result) = std::sync::mpsc::channel();
    let sender = std::thread::spawn(move || {
        let source = concat!(
            "SENDMESSAGE($_HWND_SELF,1024,123,9)\n",
            "GETMESSAGE($w,$l,$fresh)\n",
            "IF($w != 123 OR $l != 9 OR $fresh != 1)\n$bad=1/0\nEND_IF\n",
            "POSTMESSAGE($_HWND_SELF,1024,5,6)\n",
            "POSTMESSAGE($_HWND_SELF,1024,4294967296,-21)\n",
            "WAITMS(2)\n",
            "$w=0\n",
            "WHILE($w != 4294967296)\nGETMESSAGE($w,$l,$fresh)\nWAITMS(2)\nEND_CYC\n",
            "IF($l != -21 OR $fresh != 1)\n$bad=1/0\nEND_IF\n",
            "GETMESSAGE($w,$l,$fresh)\n",
            "IF($w != 4294967296 OR $l != -21 OR $fresh != 0)\n$bad=1/0\nEND_IF\n",
            "SENDMESSAGE($_HWND_SELF,1024,7,8)\n",
            "GETMESSAGE($w,$l)\n",
            "GETMESSAGE($w,$l,$fresh)\n",
            "IF($w != 7 OR $l != 8 OR $fresh != 0)\n$bad=1/0\nEND_IF\n",
            "PRINT(\"window-messages-ok\")"
        );
        if let Some(exe) = std::env::var_os("CMSDESK_TEST_EXE") {
            use crate::protocol::Request;
            use std::{
                io::Read,
                process::{Command, Stdio},
            };
            let mut child = Command::new(exe)
                .arg("--worker")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let request = Request {
                source: source.into(),
                path: std::env::temp_dir().join("messages.cms"),
                arguments: String::new(),
                owner: window,
                target: 0,
                pid: 0,
                repeats: 1,
                delay: 0,
                interval: 0,
                check: false,
                autorun: false,
                step: false,
            };
            request.send(child.stdin.as_mut().unwrap()).unwrap();
            let mut output = String::new();
            child
                .stdout
                .take()
                .unwrap()
                .read_to_string(&mut output)
                .unwrap();
            let exited = child.wait().unwrap();
            let outcome = if exited.success()
                && output.lines().any(|line| line == "log\twindow-messages-ok")
            {
                Ok(false)
            } else {
                Err(format!("Исполнитель завершился с кодом {exited}: {output}"))
            };
            finished.send(outcome).unwrap();
            return;
        }
        let script = language::compile(source, Path::new("messages.cms")).unwrap();
        let control = Control::default();
        let desktop = Desktop::new(window, Box::new(std::io::sink()));
        let mut vm = Vm::new(&script, desktop, std::env::temp_dir(), &control);
        let result = vm.run(RunOptions {
            repeats: 1,
            max_steps: 500,
            ..RunOptions::default()
        });
        finished.send(result.map(|result| result.stopped)).unwrap();
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let mut msg = win::Msg::default();
    let outcome = loop {
        while unsafe { win::PeekMessageW(&mut msg, window, 0, 0, 1) } != 0 {
            unsafe { win::DispatchMessageW(&msg) };
        }
        match result.try_recv() {
            Ok(result) => break result,
            Err(std::sync::mpsc::TryRecvError::Empty) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Err(error) => break Err(format!("Тестовое окно не получило результат: {error}")),
        }
    };
    messages::set_active(false);
    assert_eq!(messages::read(window).unwrap(), [0.0; 3]);
    assert!(messages::send(window, 0, false, 12.0, 0.0, 0.0).is_err());
    assert!(messages::send(window, 0, true, 1024.0, 0.5, 0.0).is_err());
    unsafe { win::DestroyWindow(window) };
    sender.join().unwrap();
    assert_eq!(outcome, Ok(false));
    assert!(language::compile("GETMESSAGE($w,$l,1)", Path::new("messages.cms")).is_err());
}

#[test]
fn win32_control_text_is_not_truncated() {
    use crate::{desktop::Desktop, win};
    use std::ptr::{null, null_mut};

    let window = unsafe {
        win::CreateWindowExW(
            0,
            win::wide("EDIT").as_ptr(),
            win::wide("").as_ptr(),
            4,
            0,
            0,
            0,
            0,
            0,
            0,
            win::GetModuleHandleW(null()),
            null_mut(),
        )
    };
    assert_ne!(window, 0);
    let text = "Строка 😀 ".repeat(1000);
    let source = format!(
        "$text=\"{text}\"\nHSETTEXT($_HWND_SELF,$text)\nIF(HGETTEXT($_HWND_SELF)!=$text)\n$bad=1/0\nEND_IF"
    );
    let script = language::compile(&source, Path::new("control-text.cms")).unwrap();
    let control = Control::default();
    let desktop = Desktop::new(window, Box::new(std::io::sink()));
    let mut vm = Vm::new(&script, desktop, std::env::temp_dir(), &control);
    let result = vm.run(RunOptions {
        repeats: 1,
        ..RunOptions::default()
    });
    assert_eq!(win::control_text(window).unwrap(), text);
    assert!(win::set_control_text(window, "bad\0text").is_err());
    assert_eq!(win::control_text(window).unwrap(), text);
    win::set_control_text(window, "").unwrap();
    assert_eq!(win::control_text(window).unwrap(), "");
    unsafe { win::DestroyWindow(window) };
    assert!(win::control_text(window).is_err());
    assert!(result.is_ok());
}

#[test]
fn win32_bound_input_and_stale_window() {
    use crate::{
        desktop::Desktop,
        win::{self, Handle, WndClass},
    };
    use std::ptr::null;
    thread_local! {static EVENTS:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};}
    unsafe extern "system" fn recv(h: Handle, m: u32, w: usize, l: isize) -> isize {
        let bit = match m {
            0x201 => 1,
            0x202 => 2,
            0x100 => 4,
            0x101 => 8,
            0x102 => 16,
            _ => 0,
        };
        if bit != 0 {
            EVENTS.set(EVENTS.get() | bit);
            return 0;
        }
        unsafe { win::DefWindowProcW(h, m, w, l) }
    }
    let name = win::wide("CmsDeskInputTest");
    let module = unsafe { win::GetModuleHandleW(null()) };
    let class = WndClass {
        style: 0,
        procedure: recv,
        class_extra: 0,
        window_extra: 0,
        module,
        icon: 0,
        cursor: 0,
        background: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    assert_ne!(unsafe { win::RegisterClassW(&class) }, 0);
    let h = unsafe {
        win::CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0,
            0,
            0,
            240,
            160,
            0,
            0,
            module,
            std::ptr::null_mut(),
        )
    };
    assert_ne!(h, 0);
    let c = Control::default();
    let s = language::compile(
        "LCLICK(5,5)\nKEYPRESS(#A)\nKEYSTRING(\"Я\")",
        Path::new("input.cms"),
    )
    .unwrap();
    let mut desktop = Desktop::new(h, Box::new(std::io::sink()));
    desktop.bind(h, std::process::id()).unwrap();
    let mut vm = Vm::new(&s, desktop, std::env::temp_dir(), &c);
    vm.run(RunOptions {
        repeats: 1,
        ..RunOptions::default()
    })
    .unwrap();
    let mut m = win::Msg::default();
    while unsafe { win::PeekMessageW(&mut m, h, 0, 0, 1) } != 0 {
        unsafe {
            win::DispatchMessageW(&m);
        }
    }
    assert_eq!(EVENTS.get(), 31);
    unsafe {
        win::DestroyWindow(h);
    }
    assert!(vm.host.target().unwrap_err().contains("closed"));
}

#[test]
fn local_corpus_and_wiggle() {
    let Some(path) = std::env::var_os("CMSDESK_REFERENCE") else {
        return;
    };
    fn walk(p: &Path, count: &mut usize) {
        for entry in std::fs::read_dir(p).unwrap() {
            let entry = entry.unwrap();
            let p = entry.path();
            if p.is_dir() {
                walk(&p, count);
            } else if p.extension().is_some_and(|x| x == "cms") {
                language::compile(&language::read_text(&p).unwrap(), &p).unwrap();
                *count += 1;
            }
        }
    }
    let path = std::path::PathBuf::from(path);
    let mut count = 0;
    walk(&path, &mut count);
    println!("{count} CMS files parsed");
    assert!(count >= 9);
    let source = path.join("clickermann_rdp_smooth_wiggle.cms");
    let text = language::read_text(&source).unwrap();
    let fast = text
        .lines()
        .map(|line| {
            let t = line.trim_start();
            if t.starts_with("WAIT(") || t.starts_with("WAITMS(") {
                "WAITMS(0)"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let s = language::compile(&fast, &source).unwrap();
    for x in [10, 150] {
        let c = Control::default();
        let mut vm = Vm::new(
            &s,
            Model {
                position: (x, 200),
                ..Model::default()
            },
            path.clone(),
            &c,
        );
        let r = vm
            .run(RunOptions {
                repeats: 1,
                max_steps: 500,
                ..RunOptions::default()
            })
            .unwrap();
        assert!(r.stopped);
        assert_eq!(vm.host.position, (x, 200));
        assert!(vm.host.actions.iter().any(|n| n == "WNDBUMP"));
        assert!(vm.host.actions.iter().any(|n| n == "MOVER"));
    }
}
