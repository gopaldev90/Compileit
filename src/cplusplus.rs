use crate::utils;


pub fn compile_single(file: &str, default_code_dir: &std::path::Path, extension: &str,) -> Result<(), String> {
    utils::changdir(&default_code_dir);
    utils::checkfileastitv(file);
    let file_path = utils::replaceunderscore(&file);
    let flags = utils::getflags(default_code_dir);
    let output_name = file_path.with_extension(extension);
    if let Ok(status) = std::process::Command::new("clang++").args(&flags).arg(&file_path).arg("-o").arg(&output_name).status() {
        if !status.success() {
            return Err("Compilation failed.".to_string());
        }
        Ok(())
    }else {
        return Err("nhin mila status".to_string());
    }
}


pub fn compile_project(
    prjd: &std::path::Path,
    default_code_dir: &std::path::Path,
    home: &std::path::Path,
    extension: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    let project_dir = prjd;
    let src_dir = default_code_dir.join(project_dir);
    let home_project = home.join(project_dir);

    let mainfilename = format!("{}.cpp", prjd.display());
    let mainfilepath = src_dir.join(&mainfilename);

    let extracomlib =
        std::path::PathBuf::from("/storage/emulated/0/Codes/cplusplus/lib");

    utils::checksrcexists(
        &src_dir,
        default_code_dir,
        project_dir,
    )?;

    if !mainfilepath.exists() {
        utils::error(&format!(
            "{} not found {}",
            mainfilename,
            src_dir.display()
        ));
        return Err("mainfilename does not exist".into());
    }

    let output_name = format!("{}.{}", prjd.display(), extension);
    let outputbinpath = src_dir.join(&output_name);

    let mut copy_count = utils::copy_dir(&src_dir, &home_project)?;

    if extracomlib.exists() {
        copy_count += utils::copy_dir(
            &extracomlib,
            &home_project.join("lib"),
        )?;
    }

    if copy_count == 0 && outputbinpath.exists() {
        utils::info("nothing changed. not building binary");
        return Ok(());
    }

    let mut flags = utils::getflags(&src_dir);

    let file_path = utils::replaceunderscore(
        &prjd.display().to_string()
    ).join(&mainfilename);

    flags.extend([
        file_path.to_string_lossy().into_owned(),
        "-o".to_string(),
        output_name.clone(),
    ]);

    if !utils::compile_common(
        &src_dir,
        &home_project,
        &outputbinpath,
        "clang++",
        &flags,
    )? {
        return Ok(());
    }

    let compiled_binary = home_project.join(&output_name);

    utils::moveto_dfcd(
        &outputbinpath,
        &compiled_binary,
    )
}
