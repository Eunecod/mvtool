// lib/updater/src/lib.rs

//                           |
//            _           _  | [esud] updater
//  _____ _ _| |_ ___ ___| | | 30/01/2026
// |     | | |  _| . | . | | |
// |_|_|_|\_/|_| |___|___|_| | Лицензия: MIT / Apache 2.0
//                           |

use std::env::consts::{ARCH, EXE_SUFFIX, OS};

use std::fs::{File, read_dir, remove_dir_all};
use std::path::{Path, PathBuf};

use surf::Client;
use surf::Error;
use surf::middleware::Redirect;

use smol::fs::{File as AsyncFile, create_dir_all};
use smol::io::{AsyncWriteExt, copy};

use tar::Archive;

use mvcore::models::Release;

const NAME: &str = "mvtool";

#[derive(Debug, thiserror::Error)]
pub enum UpdaterError {
    #[error("Ошибка отправки запроса на обновления: {0}")]
    RequestFailed(Error),

    #[error("Ошибка сервера текущей статус: {0}")]
    HttpStatus(u16),

    #[error("Подходящего актива для обновления не найдено")]
    AssetNotFound,

    #[error("Исполняемый файл не был найден после распаковки для замены")]
    BinaryNotFound,

    #[error("Ошибка установки обновления: {0}")]
    ExtractFailed(#[from] std::io::Error),
}

pub struct Updater {
    client: Client,
    release: Release,
}

impl Updater {
    pub async fn new(url_repository: String) -> Result<Self, UpdaterError> {
        let client = Client::new().with(Redirect::default());

        let mut response = client
            .get(url_repository)
            .header("User-Agent", NAME)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(UpdaterError::RequestFailed)?;

        if !response.status().is_success() {
            return Err(UpdaterError::HttpStatus(response.status().into()));
        }

        let release = response
            .body_json()
            .await
            .map_err(UpdaterError::RequestFailed)?;

        Ok(Self { client, release })
    }

    pub async fn update(&self) -> Result<(), UpdaterError> {
        let target = format!("{}-{}", ARCH, OS);

        let asset = self
            .release
            .assets
            .iter()
            .find(|asset| asset.name.contains(&target))
            .ok_or(UpdaterError::AssetNotFound)?;

        let update_dir = Path::new("updates");
        create_dir_all(&update_dir).await?;

        let mut response = self
            .client
            .get(&asset.browser_download_url)
            .header("User-Agent", NAME)
            .send()
            .await
            .map_err(UpdaterError::RequestFailed)?;

        if !response.status().is_success() {
            return Err(UpdaterError::HttpStatus(response.status().into()));
        }

        let archive_path = update_dir.join(&asset.name);

        let mut file = AsyncFile::create(&archive_path).await?;
        copy(&mut response, &mut file).await?;
        file.flush().await?;

        let extract_dir = update_dir.join("extracted");
        create_dir_all(&extract_dir).await?;

        smol::unblock(move || -> Result<(), UpdaterError> {
            Self::extract_archive(&archive_path, &extract_dir)?;

            let path = Self::find_file(&extract_dir, format!("{NAME}{EXE_SUFFIX}").as_str())?;
            self_replace::self_replace(&path)?;

            let _ = remove_dir_all(update_dir);

            Ok(())
        })
        .await?;

        Ok(())
    }

    pub fn tag_name(&self) -> &str {
        &self.release.tag_name
    }

    pub fn html_link(&self) -> &str {
        &self.release.html_url
    }

    pub fn body(&self) -> &str {
        &self.release.body
    }

    fn extract_archive(path: &Path, to: &Path) -> Result<(), UpdaterError> {
        let file = File::open(path)?;
        Archive::new(file).unpack(to)?;

        Ok(())
    }

    fn find_file(dir: &PathBuf, target: &str) -> Result<PathBuf, UpdaterError> {
        let entries = read_dir(dir)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_dir() {
                if let Ok(found) = Self::find_file(&path, target) {
                    return Ok(found);
                }
            } else if file_type.is_file() && entry.file_name() == target {
                return Ok(path);
            }
        }

        Err(UpdaterError::BinaryNotFound)
    }
}
