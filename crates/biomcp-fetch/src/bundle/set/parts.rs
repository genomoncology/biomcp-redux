//! Keep completed live downloads until their whole set publishes.
use crate::{
    CacheError, Leg, Mode, RequestError,
    bundle::{
        Row,
        download::part::{finish_failed, resume},
        store::{Part, create_part},
    },
};
use biomcp_types::Reason;
use std::{
    fs,
    io::{Read, Seek, Write},
};

use super::{BundlePart, BundleSet};

#[derive(Default)]
pub(super) struct Parts(Vec<Download>);

struct Download {
    key: String,
    holder: String,
    file: tempfile::NamedTempFile,
    part: Part,
}

impl Parts {
    pub(super) fn read<R: Row>(
        &mut self,
        leg: &Leg<'_>,
        set: &BundleSet<R>,
        part: &BundlePart,
        limit: u64,
        fetch: impl FnOnce() -> Result<Vec<u8>, RequestError>,
    ) -> Result<Vec<u8>, RequestError> {
        if !matches!(leg.fetch.mode, Mode::Live { .. }) {
            return fetch();
        }
        let mut download = Download::claim(leg, set, part)?;
        let body = download.body(leg, limit, fetch);
        self.0.push(download);
        body
    }

    pub(super) fn finish(self, leg: &Leg<'_>, published: bool) {
        if let Ok(cache) = leg.bundle_cache() {
            for download in self.0.into_iter().rev() {
                let discard = published || !download.part.complete();
                let _ = finish_failed(
                    cache,
                    &download.key,
                    &download.holder,
                    &download.part,
                    download.file,
                    discard,
                );
            }
        }
    }

    pub(super) fn reject_last(&mut self) {
        if let Some(download) = self.0.last_mut() {
            download.part.total = None;
        }
    }
}

impl Download {
    fn claim<R: Row>(
        leg: &Leg<'_>,
        set: &BundleSet<R>,
        part: &BundlePart,
    ) -> Result<Self, RequestError> {
        let cache = leg.bundle_cache()?;
        fs::create_dir_all(&cache.1).map_err(|_| CacheError::Filesystem)?;
        let file = create_part(&cache.1)?;
        let holder = file
            .path()
            .file_name()
            .ok_or(CacheError::Internal)?
            .to_string_lossy()
            .into_owned();
        // The first part's lease also lets stored readers detect the active set sync.
        let key = if set
            .parts
            .first()
            .is_some_and(|first| first.name == part.name)
        {
            set.name.to_owned()
        } else {
            format!("{}/{}", set.name, part.name)
        };
        let url = format!("{}{}", set.spec.base.trim_end_matches('/'), part.path);
        let path = file.path().to_string_lossy().into_owned();
        let lease = crate::cache::now().saturating_add(
            i64::try_from(leg.fetch.config.sync_budget.as_secs())
                .unwrap_or(i64::MAX)
                .saturating_add(1),
        );
        let prior = match cache.claim(&key, &url, &holder, &path, lease, leg.budget()) {
            Err(CacheError::Busy) if cache.syncing(&key, leg.budget())? => {
                return Err(leg.failure(Reason::Syncing, None).into());
            }
            result => result?,
        };
        let mut download = Self {
            key,
            holder,
            file,
            part: Part {
                path,
                bytes: 0,
                etag: None,
                total: None,
            },
        };
        resume(prior, &mut download.part, &mut download.file, true, false)?;
        Ok(download)
    }

    fn body(
        &mut self,
        leg: &Leg<'_>,
        limit: u64,
        fetch: impl FnOnce() -> Result<Vec<u8>, RequestError>,
    ) -> Result<Vec<u8>, RequestError> {
        if self.part.complete() {
            if self.part.bytes > limit {
                return Err(leg.failure(Reason::TooLarge, None).into());
            }
            let mut body = Vec::new();
            self.file.rewind().map_err(|_| CacheError::Filesystem)?;
            self.file
                .read_to_end(&mut body)
                .map_err(|_| CacheError::Filesystem)?;
            return Ok(body);
        }
        let body = fetch()?;
        self.file
            .write_all(&body)
            .map_err(|_| CacheError::Filesystem)?;
        self.part.bytes = body.len() as u64;
        self.part.total = Some(self.part.bytes);
        Ok(body)
    }
}
