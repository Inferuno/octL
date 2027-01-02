//! Normalizes ADL files

use crate::{
    error::FileError,
    parser::{self, Child, File, parse},
    tokenizer::tokenize,
};

/// The issues that the normalizer may have
#[derive(Debug)]
pub enum Issue {
    /// An issue when reading a file, like it not being there
    ReadError(std::path::PathBuf, std::io::Error),
    /// When there is an app inside of children
    UnexpectedApp(std::path::PathBuf),
    /// When an app and file name don't align
    IncorrectName(std::path::PathBuf, String),
    /// The error of a file
    FileErrors(std::path::PathBuf, String, Vec<FileError>),
}

/// Normalizes the file tree
pub fn normalize(file: File, folder: &std::path::Path) -> Result<File, Issue> {
    match file {
        File::App(mut app) => {
            if folder
                .file_stem()
                .is_some_and(|stem| stem != app.name.as_str())
            {
                return Err(Issue::IncorrectName(folder.with_extension("adl"), app.name));
            }

            let children = app.children;

            app.children = fill_children(children, folder)?;

            Ok(File::App(app))
        }

        File::BoxNode(mut node) => {
            if folder
                .file_stem()
                .is_some_and(|stem| stem != node.name.as_str())
            {
                return Err(Issue::IncorrectName(
                    folder.with_extension("adl"),
                    node.name,
                ));
            };

            let children = node.children;

            node.children = fill_children(children, folder)?;

            Ok(File::BoxNode(node))
        }
    }
}

fn read_box(path: &std::path::Path) -> Result<parser::BoxNode, Issue> {
    let file = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => return Err(Issue::ReadError(path.to_path_buf(), error)),
    };

    let mut errors = Vec::new();

    let tokenized = tokenize(&file);

    for error in tokenized.errors {
        errors.push(FileError::Tokenizer(error));
    }

    match parse(tokenized.tokens) {
        Ok(File::BoxNode(node)) if errors.is_empty() => {
            if path
                .file_stem()
                .is_some_and(|stem| stem != node.name.as_str())
            {
                return Err(Issue::IncorrectName(path.to_path_buf(), node.name));
            }

            return Ok(node);
        }
        Ok(File::App(_)) => return Err(Issue::UnexpectedApp(path.to_path_buf())),
        Err(problems) => {
            for problem in problems {
                errors.push(FileError::Parser(problem));
            }
        }

        Ok(_) => {}
    };

    Err(Issue::FileErrors(path.to_path_buf(), file, errors))
}

fn fill_children(children: Vec<Child>, folder: &std::path::Path) -> Result<Vec<Child>, Issue> {
    let mut filled = Vec::new();

    for child in children {
        match child {
            Child::Path(path) => {
                let path = &folder.join(format!("{}.adl", path.file));

                let mut node = read_box(path)?;

                node.children = fill_children(node.children, &path.with_extension(""))?;

                filled.push(Child::Box(Box::new(node)));
            }

            Child::Box(mut node) => {
                node.children = fill_children(node.children, &folder.join(&node.name))?;

                filled.push(Child::Box(node));
            }
        };
    }

    Ok(filled)
}
