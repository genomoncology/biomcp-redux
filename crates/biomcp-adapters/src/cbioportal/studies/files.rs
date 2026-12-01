//! Exact DataHub directory metadata under the existing restricted source declaration.
use super::super::SPEC;
use biodata::{StudyBlobSha, StudyFile, StudyFileKind, StudyId, Text};
use biomcp_fetch::Input;
use biomcp_fetch::{BadReply, Freshness, Leg, Reply, RequestError};
use serde::Deserialize;
use std::collections::BTreeSet;
/// Complete source directory and its acquisition metadata, without file contents.
#[derive(Debug)]
pub struct Directory {
    /// Native ordered references, absent when GitHub reports a missing directory.
    pub window: Option<crate::NativeWindow<StudyFile>>,
    /// Publisher LICENSE link, discovered across the whole directory.
    pub license_notice: Option<Text>,
    /// Original response acquisition time.
    pub acquired: Option<u64>,
}
#[derive(Deserialize)]
struct Entry {
    name: Text,
    path: Text,
    html_url: Text,
    download_url: Option<Text>,
    sha: StudyBlobSha,
    size: u64,
    #[serde(rename = "type")]
    kind: StudyFileKind,
}
#[derive(Deserialize)]
#[serde(transparent)]
struct Entries(Vec<Entry>);

#[derive(Deserialize)]
#[serde(untagged)]
enum Contents {
    Directory(Entries),
    Missing(MissingDirectory),
}

#[derive(Deserialize)]
struct MissingDirectory {
    message: Box<str>,
    documentation_url: Box<str>,
    status: Box<str>,
}

impl Reply for Contents {
    fn check(&self) -> Result<(), BadReply> {
        match self {
            Self::Directory(entries) => {
                let mut paths = BTreeSet::new();
                entries
                    .0
                    .iter()
                    .all(|r| paths.insert(r.path.as_str()))
                    .then_some(())
                    .ok_or(BadReply)
            }
            Self::Missing(_) => Ok(()),
        }
    }

    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        match (self, status) {
            (Self::Directory(_), 200..=299) => Ok(()),
            (Self::Missing(reply), 404)
                if reply.message.as_ref() == "Not Found"
                    && reply.status.as_ref() == "404"
                    && reply.documentation_url.as_ref()
                        == "https://docs.github.com/rest/repos/contents#get-repository-content" =>
            {
                Ok(())
            }
            _ => Err(BadReply),
        }
    }
}
impl Entry {
    fn matches(&self, id: &StudyId) -> bool {
        let path = format!("public/{id}/{}", self.name);
        self.path.as_str() == path
            && !self.name.as_str().contains('/')
            && !matches!(self.name.as_str(), "." | "..")
            && self.html_url.as_str()
                == format!(
                    "https://github.com/cBioPortal/datahub/{}/master/{path}",
                    match self.kind {
                        StudyFileKind::File => "blob",
                        StudyFileKind::Directory => "tree",
                    }
                )
            && self.download_url.as_ref().is_none_or(|url| {
                url.as_str()
                    == format!("https://raw.githubusercontent.com/cBioPortal/datahub/master/{path}")
            })
    }
    fn mapped(self) -> StudyFile {
        StudyFile {
            name: self.name,
            path: self.path,
            html_url: self.html_url,
            download_url: self.download_url,
            sha: self.sha,
            repository_blob_size: self.size,
            kind: self.kind,
        }
    }
}
/// Read only one exact contents directory. No entry download URL is requested.
pub fn files(
    leg: &Leg<'_>,
    id: &StudyId,
    offset: u32,
    limit: u32,
) -> Result<Directory, RequestError> {
    let url = format!(
        "{}/repos/cBioPortal/datahub/contents/public/{id}",
        super::super::GITHUB_ORIGIN
    );
    let endpoint = SPEC
        .download(&url)?
        .fresh(Freshness::Days(1))
        .bytes(100_000)
        .json_absence();
    let received = leg.call(
        &endpoint,
        Input::Params(&[]),
        biomcp_fetch::Read::<Contents>::json().check(&|reply| match reply {
            Contents::Directory(entries) if !entries.0.iter().all(|v| v.matches(id)) => {
                Err(BadReply)
            }
            _ => Ok(()),
        }),
    )?;
    let Contents::Directory(reply) = received.value else {
        return Ok(Directory {
            window: None,
            license_notice: None,
            acquired: None,
        });
    };
    let license_notice = reply
        .0
        .iter()
        .find(|r| r.name.as_str() == "LICENSE" && r.kind == StudyFileKind::File)
        .map(|r| r.html_url.clone());
    Ok(Directory {
        window: Some(crate::NativeWindow::local(
            reply.0.into_iter().map(|row| Some(row.mapped())).collect(),
            offset,
            limit,
        )),
        license_notice,
        acquired: received
            .meta
            .fetched
            .map(u64::try_from)
            .transpose()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cbioportal, None))?,
    })
}
