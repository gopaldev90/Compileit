use std::path::Path;
use std::process::Command;
use crate::utils;

pub fn compile_project(
    default_code_dir: &std::path::Path,
    home: &std::path::Path,
    extension: &str,
    prjd: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let project_dir = Path::new(prjd);
    utils::changdir(default_code_dir);
    let home_project = home.join(project_dir);
    let src_dir = default_code_dir.join(project_dir);
    utils::checksrcexists(
        &src_dir,
        default_code_dir,
        project_dir,
    )?;
    let mainfilename = "main.go";
    let mainfilepath = src_dir.join(mainfilename);
    if !mainfilepath.exists() {
        utils::error(&format!(
            "{} not found in {}",
            mainfilename,
            src_dir.display()
        ));
        return Err("main.go does not exist".into());
    }
    let copyganna = utils::copy_dir(
        &src_dir,
        &home_project,
    )?;
    let output_name = format!("{}.{}", prjd, extension);
    let outputbinpath = src_dir.join(&output_name);
    if copyganna == 0 && outputbinpath.exists() {
        utils::info("nothing changed. not building binary");
        return Ok(());
    }
    let flags = utils::getflags(&src_dir);
    utils::changdir(&home_project);
    let gomod = home_project.join("go.mod");
    if !gomod.exists() {
        let status = Command::new("go")
            .args(["mod", "init", prjd])
            .status()?;
        if !status.success() {
            return Err("Go module initialization failed".into());
        }
    }
    let status = Command::new("go")
        .args(&flags)
        .arg("-o")
        .arg(&output_name)
        .status()?;
    if !status.success() {
        return Err("Compilation failed".into());
    }
    let compiled_binary = home_project.join(&output_name);
    if !compiled_binary.exists() {
        return Err("Compiled binary not found".into());
    }
    utils::move_file(&compiled_binary,&outputbinpath,)?;
    Ok(())
}


pub fn compile_single(
    file: &str,
    default_code_dir: &Path,
    extension: &str,
) -> Result<(), String> {
    utils::changdir(default_code_dir);
    utils::checkfileastitv(file);
    let file_path = utils::replaceunderscore(file);
    let flags = utils::getflags(default_code_dir);
    let output_name = file_path.with_extension(extension);
    let status = Command::new("go")
        .args(&flags)
        .arg("-o")
        .arg(&output_name)
        .arg(&file_path)
        .status()
        .map_err(|e| format!("Failed to execute go build: {}", e))?;
    if !status.success() {
        return Err("Compilation failed.".to_string());
    }
    Ok(())
}
