//! Normalizes ADL files

use crate::{
    parser::{self, Child, File, parse},
    tokenizer::tokenize,
};

/// Normalizes the file tree
pub fn normalize(file: File, folder: &std::path::Path) -> File {
    match file {
        File::App(mut app) => {
            let children = app.children;

            app.children = fill_children(children, folder);

            File::App(app)
        }

        File::BoxNode(node) => File::BoxNode(node),
    }
}

fn read_box(path: &std::path::Path) -> parser::BoxNode {
    match parse(tokenize(&std::fs::read_to_string(&path).unwrap()).tokens).unwrap() {
        File::BoxNode(none) => none,
        File::App(_) => todo!("it's an app"),
    }
}

fn fill_children(children: Vec<Child>, folder: &std::path::Path) -> Vec<Child> {
    let mut filled = Vec::new();

    for child in children {
        match child {
            Child::Path(path) => {
                let path = &folder.join(format!("{}.adl", path.file));

                let mut node = read_box(path);

                node.children = fill_children(node.children, &path.with_extension(""));

                filled.push(Child::Box(Box::new(node)));
            }

            Child::Box(mut node) => {
                node.children = fill_children(node.children, &folder.join(&node.name));

                filled.push(Child::Box(node));
            }
        };
    }

    filled
}
