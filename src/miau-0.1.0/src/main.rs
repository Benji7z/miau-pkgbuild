use std::path::PathBuf;
use std::process;
use rand::RngExt;
use std::fs;

fn get_random_file(dir: PathBuf) -> Option<PathBuf> {
    let mut rng = rand::rng();
    let mut selected= None;
    let mut count = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let ext = path.extension().unwrap_or_default();
        if path.is_file() && (ext == "png" || ext == "jpeg" || ext == "jpg" || ext == "webp") {
            count += 1;
            if rng.random_range(0..count) == 0 {
                selected = Some(path);
            }
        }
    }
    selected
}

fn main() {
    let mut dir = dirs::data_dir().unwrap().join("miau");
    if !dir.exists() {
        dir = PathBuf::from("/usr/share/miau");
    }
    let file = get_random_file(dir);
    process::Command::new("chafa")
                                    .arg(file.expect("No files were found!"))
                                    .status()
                                    .expect("Something went wrong!");
}
