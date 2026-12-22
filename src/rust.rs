use crate::utils;
use toml;

fn tomlcontprjnam(file_path: std::path::PathBuf) -> Result<String, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| {
            utils::error(&format!(
                "Failed to read Cargo.toml: {}",
                e
            ));
            e
        })?;

    let value: toml::Value = toml::from_str(&content)
        .map_err(|e| {
            utils::error(&format!(
                "Failed to parse Cargo.toml: {}",
                e
            ));
            e
        })?;

    let name = value
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .ok_or_else(|| {
            let msg = "Missing or invalid package.name in Cargo.toml";
            utils::error(msg);
            std::io::Error::new(std::io::ErrorKind::InvalidData, msg)
        })?;
    Ok(name.to_string())
}

pub fn compile_project(
    default_code_dir: &std::path::Path,
    home: &std::path::Path,
    extension: &str,
    prjd: &str,
    mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let project_dir = std::path::Path::new(prjd);
    let project_root = default_code_dir.join(project_dir);
    let home_project = home.join(project_dir);
    let src_dir = project_root.join("src");
    let home_src = home_project.join("src");
    let dest_dir = project_root.clone();
    let exe_name = format!("{prjd}.{extension}");
    let release_dir = home_project.join("target/release");
    let renamed_bin = release_dir.join(&exe_name);
    let outputbinpath = dest_dir.join(&exe_name);
    let cargo_lock = "Cargo.lock";
    utils::checksrcexists(
        &src_dir,
        default_code_dir,
        &project_dir.to_path_buf(),
    )?;
    let projectnamestring=tomlcontprjnam(project_root.join("Cargo.toml"),)?;
    let mut copy_count = utils::copy_dir(&src_dir, &home_src)?;
    for file in ["Cargo.toml", cargo_lock] {
        let src = project_root.join(file);
        let dst = home_project.join(file);
        if src.exists() {
            if utils::copy_file(&src, &dst)?
                != utils::CopyState::NoChange
            {
                copy_count += 1;
            }
        } else if file == "Cargo.toml" {
            return Err(format!("{file} not found").into());
        }
    }
    if copy_count == 0 && outputbinpath.exists() {
        utils::info("nothing changed. not building binary");
        return Ok(());
    }
    utils::changdir(&home_project);
    if mode {
        let status = std::process::Command::new("cargo")
            .arg("run")
            .status()?;

        if !status.success() {
            return Err("Cargo run failed".into());
        }
        return Ok(());
    }
    let flags = utils::getflags(&project_root);
    let status = std::process::Command::new("cargo")
        .args(&flags)
        .status()?;

    if !status.success() {
        return Err("Build failed".into());
    }
    let original_bin = release_dir.join(projectnamestring);
    std::fs::rename(&original_bin, &renamed_bin)?;
    utils::copy_file(
        &home_project.join(cargo_lock),
        &dest_dir.join(cargo_lock),
    )?;
    utils::moveto_dfcd(&outputbinpath, &renamed_bin)
}


pub fn compile_single(file: &str, default_code_dir: &std::path::Path, extension: &str)-> Result<(), Box<dyn std::error::Error>> {
    utils::changdir(default_code_dir);
    utils::checkfileastitv(file);
    let mut file_name = file.to_string();
    let new_name = file_name.replace(' ', "_");
    if new_name != file_name {
        std::fs::rename(&file_name, &new_name).expect("rename failed");
        file_name = new_name;
    }
    let status = std::process::Command::new("rustc").arg(&file_name).status().expect("failed to run rustc");
    if !status.success() {
        return Err("Build failed".into());
    }
    let bin = file_name.strip_suffix(".rs").unwrap_or(&file_name);
    if !std::path::Path::new(bin).is_file() {
        return Err("Executable not found after compilation".into());
    }
    let exe_name = format!("{bin}{extension}");
    std::fs::rename(bin, &exe_name).expect("failed to rename binary");
    Ok(())
}
