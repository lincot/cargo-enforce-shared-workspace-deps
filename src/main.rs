use ::anyhow::Context as _;
use ::cargo_metadata::MetadataCommand;
use ::std::collections::HashMap;
use ::toml::Value;

#[derive(Default)]
struct Cli {
    ban_path_deps: bool,
}

impl Cli {
    fn parse() -> ::anyhow::Result<Self> {
        let mut args = ::std::env::args().skip(1).peekable();
        let crate_name = env!("CARGO_PKG_NAME");
        if let Some(cargo_subcommand_name) = crate_name.strip_prefix("cargo-") {
            if args.peek().map(String::as_str) == Some(cargo_subcommand_name) {
                args.next();
            }
        }

        let mut cli = Self::default();
        for arg in args {
            match arg.as_str() {
                "--ban-path-deps" => cli.ban_path_deps = true,
                _ => ::anyhow::bail!("Unrecognized option: '{arg}'"),
            }
        }
        Ok(cli)
    }
}

fn main() -> ::anyhow::Result<()> {
    let cli = Cli::parse()?;

    let metadata = MetadataCommand::new()
        .exec()
        .context("Unable to read Cargo manifest")?;

    let mut offending_pkgs = HashMap::new();

    for (path, name) in metadata
        .workspace_packages()
        .iter()
        .map(|p| (&p.manifest_path, &p.name))
    {
        let toml_file = ::std::fs::read_to_string(path)
            .with_context(|| format!("Unable to read {path} for {name}"))?;
        let toml = ::toml::from_str::<::toml::Table>(&toml_file)
            .with_context(|| format!("Unable to parse toml for {name} at {path}"))?;

        let offending_deps = offending_deps(toml, cli.ban_path_deps);

        if !offending_deps.is_empty() {
            offending_pkgs.insert(name, offending_deps);
        }
    }

    if !offending_pkgs.is_empty() {
        println!("There are packages not referencing your workspace...");
        for (name, offenses) in offending_pkgs {
            println!("Package = {name}");
            for offense in offenses {
                println!(" - {offense}");
            }
            println!()
        }
        ::anyhow::bail!("corrections required");
    }

    Ok(())
}

fn offending_deps(table: ::toml::Table, ban_path_deps: bool) -> Vec<String> {
    let mut offenses = vec![];

    if let Some(deps) = table.get("dependencies").and_then(Value::as_table) {
        for (name, dep) in deps {
            if !valid_package_dep(dep, ban_path_deps) {
                offenses.push(name.clone());
            }
        }
    }

    if let Some(deps) = table.get("dev-dependencies").and_then(Value::as_table) {
        for (name, dep) in deps {
            if !valid_package_dep(dep, ban_path_deps) {
                offenses.push(name.clone());
            }
        }
    }

    offenses
}

fn valid_package_dep(dep: &Value, ban_path_deps: bool) -> bool {
    // only a table can determine if it's a workspace, if
    // it's not a table may as well give up now
    let Some(table) = dep.as_table() else {
        return false;
    };

    if !ban_path_deps && table.get("path").and_then(Value::as_str).is_some() {
        return true;
    }

    table
        .get("workspace")
        .and_then(Value::as_bool)
        .unwrap_or_default()
}
