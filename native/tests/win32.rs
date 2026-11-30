use crate::{
    language,
    vm::{Control, RunOptions, Vm},
};
use std::path::Path;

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
