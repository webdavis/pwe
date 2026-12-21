use std::io;
use std::path::Path;

pub fn installed<'a>(pwe: Result<&'a Path, &io::Error>) -> Result<&'a str, String> {
    match pwe {
        Err(why) => Err(format!("pwe: cannot tell where it is installed: {why}\n")),
        Ok(pwe) => pwe
            .to_str()
            .ok_or_else(|| "pwe: cannot tell where it is installed\n".to_string()),
    }
}
