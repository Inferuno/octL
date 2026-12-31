use std::fs;

const STYLES_EXPLAN: &str = "¡This file can be deleted!

Inside of styles/ you can put ADLS files, or ADL styles.

An adls file may look like this:
(styles/warnings.adls)
```
danger [
    text_color: #FF0000
]
```

This can be used in an ADL file like this:
```
danger: box, style(.warnings.danger) []
```

Read more:
    *SORRY, not made (yet)*
";

const ASSETS_EXPLAN: &str = "¡This file can be deleted!

Inside of assets/ you can put assets, they go into respective sub folders, like:
- pictures/
(more of these may exist in the future)

In an ADL file they are used like:
```
picture_box: box [
    picture: .plane // path to `assets/pictures/plane.svg`
]
```

Read more:
    *SORRY, not made (yet)*
";

const TOML: &str = r#"# These are the settings for this app's ADL.
# Read this before releasing your app.

adl = "0.0.1"
name = "{name}"

# This makes your app malleable. People can change the app's ADL and ADLS files (but not the code).
reskinnable = true
"#;

pub fn new(name: &str) -> std::io::Result<()> {
    println!("creating app: {name}.");

    let old_name = name;

    let name = &match to_snake_case(name) {
        Some(name) => {
            if name != old_name {
                println!(
                    "The name has characters ADL can't understand, like a space; it has been changed to: {name} (snake_case)."
                )
            };

            name
        }
        None => {
            eprintln!(
                "\x1b[31mcouldn't create `{name}`\x1b[0m: `{name}` contains a number or underscore at the front."
            );
            return Ok(());
        }
    };

    if name.contains("/") {
        eprintln!("\x1b[31mcouldn't create `{name}`\x1b[0m: A name can't have a / in it");
        return Ok(());
    }

    if std::path::Path::new(name).exists() {
        eprintln!("\x1b[31mcouldn't create `{name}`\x1b[0m: `{name}` already exists.");
        return Ok(());
    }

    fs::create_dir_all(format!("./{name}/adl/styles/"))?;
    fs::create_dir_all(format!("./{name}/adl/assets/"))?;

    fs::write(
        format!("./{name}/adl/adl.toml"),
        TOML.replace("{name}", old_name),
    )?;
    fs::write(format!("./{name}/adl/{name}.adl"), format!("{name} []\n"))?;

    fs::write(
        format!("./{name}/adl/styles/explanation.txt"),
        STYLES_EXPLAN,
    )?;
    fs::write(
        format!("./{name}/adl/assets/explanation.txt"),
        ASSETS_EXPLAN,
    )?;

    println!(
        "\x1b[32msuccessfully created app {name}!\x1b[0m Please read the adl.toml in {name}/adl/.\n\nTo run use these commands:\ncd {name}\nadl run"
    );

    Ok(())
}

pub fn init() -> std::io::Result<()> {
    let folder = std::env::current_dir()?;
    let name = folder.file_name().unwrap().to_string_lossy();

    let old_name = &*name;

    let name = &match to_snake_case(&name) {
        Some(name) => {
            if name != old_name {
                println!(
                    "The name has characters ADL can't understand, like a space; it has been changed to: {name} (snake_case)."
                )
            };

            name
        }
        None => {
            eprintln!(
                "\x1b[31mcouldn't create `{name}`\x1b[0m: `{name}` contains a number or underscore at the front."
            );
            return Ok(());
        }
    };

    println!("creating app (in directory): {name}.");

    if name.contains("/") {
        eprintln!("\x1b[31mcouldn't create `{name}`\x1b[0m: A name can't have a / in it");
        return Ok(());
    }

    if std::path::Path::new("adl").exists() {
        eprintln!("\x1b[31mcouldn't create `{name}`\x1b[0m: `{name}` already exists.");
        return Ok(());
    }

    fs::create_dir_all(format!("./adl/styles/"))?;
    fs::create_dir_all(format!("./adl/assets/"))?;

    fs::write(format!("./adl/adl.toml"), TOML.replace("{name}", old_name))?;
    fs::write(format!("./adl/{name}.adl"), format!("{name} []\n"))?;

    fs::write(format!("./adl/styles/explanation.txt"), STYLES_EXPLAN)?;
    fs::write(format!("./adl/assets/explanation.txt"), ASSETS_EXPLAN)?;

    println!(
        "\x1b[32msuccessfully created app in directory!\x1b[0m Please read the adl.toml in adl/.\n\nTo run use these commands:\ncd {name}\nadl run"
    );

    Ok(())
}

fn to_snake_case(string: &str) -> Option<String> {
    if string.starts_with(|c| matches!(c, '0'..='9' | '_')) {
        return None;
    }

    let snake_case = string.replace("-", "_").replace(" ", "_").to_lowercase();

    if string
        .chars()
        .all(|c| !matches!(c, 'a'..='z' | '_' | '0'..='9'))
    {
        return None;
    }

    Some(snake_case)
}
