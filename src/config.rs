use std::{env, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub download_dir: PathBuf,
    pub download_archive: PathBuf,
    pub post_install_script: Option<PathBuf>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("HOST").map_err(|_| "HOST must be set")?;

        let port = env::var("PORT")
            .map_err(|_| "PORT must be set")?
            .parse::<u16>()
            .map_err(|_| "PORT must be a valid number")?;

        let download_dir =
            PathBuf::from(env::var("DOWNLOAD_URL").map_err(|_| "DOWNLOAD_URL must be set")?);
        if !download_dir.exists() {
            return Err(format!(
                "DOWNLOAD_URL does not exist: {}",
                download_dir.display()
            ));
        }

        let download_archive = PathBuf::from(
            env::var("DOWNLOAD_ARCHIVE").map_err(|_| "DOWNLOAD_ARCHIVE must be set")?,
        );
        if !download_archive.exists() {
            return Err(format!(
                "DOWNLOAD_ARCHIVE does not exist: {}",
                download_archive.display()
            ));
        }

        let post_install_script = match env::var("POST_INSTALL_SCRIPT") {
            Ok(p) if !p.is_empty() => {
                let path = PathBuf::from(p);
                if !path.exists() {
                    return Err(format!(
                        "POST_INSTALL_SCRIPT does not exist: {}",
                        path.display()
                    ));
                }
                Some(path)
            }
            _ => None,
        };

        Ok(Self {
            host,
            port,
            download_dir,
            download_archive,
            post_install_script,
        })
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
