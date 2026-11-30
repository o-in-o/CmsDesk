use super::support::Scratch;
use crate::{
    language::Value,
    vm::{Argument, Control},
};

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
