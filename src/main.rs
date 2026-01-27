use ::anyhow::Context as _;
use ::cargo_metadata::MetadataCommand;
use ::std::collections::HashMap;
use ::toml::Value;

fn main() -> ::anyhow::Result<()> {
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

        let offending_deps = offending_deps(toml);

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

fn offending_deps(table: ::toml::Table) -> Vec<String> {
    let mut offenses = vec![];

    if let Some(deps) = table.get("dependencies").and_then(Value::as_table) {
        for (name, dep) in deps {
            if !valid_package_dep(dep) {
                offenses.push(name.clone());
            }
        }
    }

    if let Some(deps) = table.get("dev-dependencies").and_then(Value::as_table) {
        for (name, dep) in deps {
            if !valid_package_dep(dep) {
                offenses.push(name.clone());
            }
        }
    }

    offenses
}

fn valid_package_dep(dep: &Value) -> bool {
    // only a table can determine if it's a workspace, if
    // it's not a table may as well give up now
    let Some(table) = dep.as_table() else {
        return false;
    };

    if table.get("path").and_then(Value::as_str).is_some() {
        return true;
    }

    table
        .get("workspace")
        .and_then(Value::as_bool)
        .unwrap_or_default()
}
