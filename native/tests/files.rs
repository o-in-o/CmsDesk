use super::support::{Model, Scratch};
use crate::{
    language,
    vm::{Control, RunOptions, Vm},
};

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
