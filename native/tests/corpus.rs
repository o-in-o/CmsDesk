use super::support::Model;
use crate::{
    language,
    vm::{Control, RunOptions, Vm},
};
use std::path::Path;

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
