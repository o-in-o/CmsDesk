use super::keys::{KEYS, Key, Keystrokes};
use super::session::next_generation;
use super::*;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetKeyboardState(keys: &mut [u8; 256]) -> i32;
    fn SetKeyboardState(keys: &[u8; 256]) -> i32;
    fn IsWindowEnabled(window: Handle) -> i32;
}

#[test]
fn ctrl_a_selects_text_in_each_remote_setting() {
    let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
    let panel = embedded(owner).unwrap();
    let state = panel_data(panel).unwrap();
    let fields = {
        let state = state.panel.borrow();
        [state.server.input, state.port.input, state.user.input]
    };
    let mut original = [0; 256];
    assert_ne!(unsafe { GetKeyboardState(&mut original) }, 0);
    let mut ctrl = original;
    ctrl[0x11] = 0x80;
    ctrl[0x12] = 0;
    assert_ne!(unsafe { SetKeyboardState(&ctrl) }, 0);
    let selections = fields.map(|field| {
        set_text(field, "1234");
        send(field, super::super::EM_SETSEL, 2, 2);
        send(field, 0x0100, usize::from(b'A'), 1);
        send(field, 0x0102, 1, 1);
        (send(field, 0x00b0, 0, 0), edit_text(field, 10).unwrap())
    });
    unsafe {
        SetKeyboardState(&original);
        win::DestroyWindow(owner);
    }
    assert_eq!(
        selections,
        std::array::from_fn(|_| (4 << 16, "1234".into()))
    );
}

#[test]
fn chord_releases_modifiers_in_reverse_order() {
    let chord = Keystrokes::new([true, true, true], Key::extended("←", 0x4b, 32));
    assert_eq!(chord.count, 8);
    assert_eq!(chord.releases, [0, 0, 0, 0, -1, -1, -1, -1]);
    assert_eq!(
        chord.data.map(|data| (data >> 16) as u8),
        [0x1d, 0x38, 0x2a, 0x4b, 0x4b, 0x2a, 0x38, 0x1d],
    );
    assert_eq!(chord.data[3] & 0x2100_0000, 0x2100_0000);
    assert_eq!(chord.data[4] as u32 & 0xe100_0000, 0xe100_0000);
}

#[test]
fn windows_rdp_control_can_be_embedded_and_configured() {
    let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
    let panel = embedded(owner).unwrap();
    position(panel, 0, 0, 900, 600);
    let generation = next_generation();
    let client = activex::Client::new(panel, generation).unwrap();
    let host = client.window();
    assert_ne!(unsafe { IsChild(panel, host) }, 0);
    client
        .configure("127.0.0.1", 3390, "Test", true, (960, 540))
        .unwrap();
    assert!(client.fullscreen_is_configured().unwrap());
    let state = panel_data(panel).unwrap();
    let disconnect_button = {
        let mut state = state.panel.borrow_mut();
        state.generation = generation;
        state.session = Some(Session::Connecting(client));
        state.update_controls();
        state.disconnect
    };
    send(panel, 0x111, DISCONNECT.into(), disconnect_button);
    assert!(state.panel.borrow().session.is_none());
    assert_eq!(unsafe { win::IsWindow(host) }, 0);
    unsafe { win::DestroyWindow(owner) };
    assert!(panel_data(panel).is_none());
}

#[test]
fn connected_display_settings_remain_available_after_resize() {
    let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
    let window = embedded(owner).unwrap();
    position(window, 0, 34, 960, 600);
    let state = panel_data(window).unwrap();
    let client = activex::Client::new(window, next_generation()).unwrap();
    assert!(client.display_resize_is_available());
    let (initial_size, fit, save, server) = {
        let mut panel = state.panel.borrow_mut();
        let size = panel.viewport_size();
        client.configure("127.0.0.1", 3389, "", true, size).unwrap();
        panel.last_display_size = Some(activex::desktop_size(size.0, size.1));
        send(panel.fit, BM_SETCHECK, 1, 0);
        panel.session = Some(Session::Connected(client));
        panel.update_controls();
        (size, panel.fit, panel.save, panel.server.input)
    };
    assert_ne!(unsafe { IsWindowEnabled(fit) }, 0);
    assert_ne!(unsafe { IsWindowEnabled(save) }, 0);
    assert_eq!(unsafe { IsWindowEnabled(server) }, 0);
    assert_eq!(state.panel.borrow().display_target(), None);

    position(window, 0, 34, 1441, 800);
    let panel = state.panel.borrow();
    assert!(panel.viewport_size().0 > initial_size.0);
    let (width, height) = panel.viewport_size();
    assert_eq!(panel.display_target(), Some((width & !1, height)));
    drop(panel);

    send(fit, BM_SETCHECK, 0, 0);
    send(window, WM_COMMAND, FIT.into(), fit);
    {
        let panel = state.panel.borrow();
        assert_eq!(panel.display_target(), None);
        let client = panel.session.as_ref().unwrap().client();
        assert!(!client.smart_sizing().unwrap());
    }
    unsafe { win::DestroyWindow(owner) };
}

#[test]
fn fullscreen_events_use_monitor_bounds_and_restore_the_viewport() {
    let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
    let window = embedded(owner).unwrap();
    position(window, 0, 34, 960, 600);
    let state = panel_data(window).unwrap();
    let generation = next_generation();
    let client = activex::Client::new(window, generation).unwrap();
    let host = client.window();
    let button = {
        let mut panel = state.panel.borrow_mut();
        assert_eq!(unsafe { IsWindowEnabled(panel.fullscreen_button) }, 0);
        send(panel.fit, BM_SETCHECK, 1, 0);
        panel.generation = generation;
        panel.session = Some(Session::Connected(client));
        panel.update_controls();
        panel.fullscreen_button
    };
    assert_ne!(unsafe { IsWindowEnabled(button) }, 0);

    let set_mode = |event| {
        send(
            window,
            activex::WM_EVENT,
            generation,
            (i64::from(event) << 32) as isize,
        )
    };
    set_mode(activex::ENTER_FULLSCREEN);
    let monitor = monitor_info(window).unwrap().bounds;
    assert_eq!(
        state.panel.borrow().display_target(),
        Some(activex::desktop_size(monitor.width(), monitor.height()))
    );
    position(window, 0, 34, 1000, 650);
    set_mode(activex::LEAVE_FULLSCREEN);
    {
        let panel = state.panel.borrow();
        let (width, height) = panel.viewport_size();
        assert_eq!(
            panel.display_target(),
            Some(activex::desktop_size(width, height))
        );
        assert_eq!(panel.session.as_ref().unwrap().client().window(), host);
        assert_eq!(win::rect(host, true).unwrap().width(), width);
    }
    unsafe { win::DestroyWindow(owner) };
}

#[test]
fn resizing_embedded_remote_lays_out_its_controls() {
    let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
    let panel = embedded(owner).unwrap();
    position(panel, 0, 34, 960, 600);
    let state = panel_data(panel).unwrap();
    let (server, user, modifier, last_key) = {
        let state = state.panel.borrow();
        (
            state.server.input,
            state.user.input,
            state.modifiers[0],
            state.keys[KEYS.len() - 1],
        )
    };
    let wide = [
        win::rect(server, true).unwrap().width(),
        win::rect(user, true).unwrap().width(),
        win::rect(modifier, false).unwrap().top,
        win::rect(last_key, false).unwrap().top,
    ];
    position(panel, 0, 34, 640, 360);
    let narrow = [
        win::rect(server, true).unwrap().width(),
        win::rect(user, true).unwrap().width(),
        win::rect(modifier, false).unwrap().top,
        win::rect(last_key, false).unwrap().top,
    ];
    unsafe { win::DestroyWindow(owner) };
    assert!(
        wide[0] > narrow[0] && narrow[0] > 200,
        "{wide:?}, {narrow:?}"
    );
    assert!(
        wide[1] > narrow[1] && narrow[1] > 160,
        "{wide:?}, {narrow:?}"
    );
    assert_eq!(wide[2], wide[3]);
    assert!(
        narrow[2] < narrow[3] && narrow[3] < wide[3],
        "{wide:?}, {narrow:?}"
    );
}
