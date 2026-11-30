//! Own a bundle transfer file and reuse the previous holder’s recorded bytes.
use super::store::{Meta, Part, create_part};
use crate::{CacheError, Deadline, Leg, RequestError, cache::Cache};
use biomcp_types::Reason;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    time::Duration,
};

pub(super) fn reset(file: &mut tempfile::NamedTempFile, part: &mut Part) -> Result<(), CacheError> {
    file.as_file_mut()
        .set_len(0)
        .map_err(|_| CacheError::Filesystem)?;
    file.seek(SeekFrom::Start(0))
        .map_err(|_| CacheError::Filesystem)?;
    part.bytes = 0;
    part.etag = None;
    part.total = None;
    Ok(())
}
pub(super) fn strong(etag: Option<&str>) -> bool {
    etag.is_some_and(|e| {
        e.starts_with('"')
            && e.ends_with('"')
            && e.len() > 2
            && !e.contains('\r')
            && !e.contains('\n')
    })
}
pub(super) fn header(response: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}
pub(super) fn range(value: &str) -> Option<(u64, u64, u64)> {
    let (span, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = span.split_once('-')?;
    let (start, end, total) = (start.parse().ok()?, end.parse().ok()?, total.parse().ok()?);
    (start <= end && end < total).then_some((start, end, total))
}
pub(super) fn conditional(
    part: &Part,
    old: Option<&Meta>,
) -> Result<Vec<(&'static str, String)>, CacheError> {
    let mut headers = Vec::new();
    if part.bytes > 0 {
        headers.push(("Range", format!("bytes={}-", part.bytes)));
        headers.push(("If-Match", part.etag.clone().ok_or(CacheError::Internal)?));
    } else if let Some(old) = old {
        if let Some(etag) = &old.etag {
            headers.push(("If-None-Match", etag.clone()));
        } else if let Some(date) = &old.modified {
            headers.push(("If-Modified-Since", date.clone()));
        }
    }
    Ok(headers)
}

fn resume(
    prior: Option<Part>,
    part: &mut Part,
    file: &mut tempfile::NamedTempFile,
    reuse: bool,
    resume_tsv: bool,
) -> Result<(), CacheError> {
    if let Some(prior) = prior {
        if reuse
            && (prior.complete() || resume_tsv && strong(prior.etag.as_deref()) && prior.bytes > 0)
            && let Ok(input) = fs::File::open(&prior.path)
        {
            let copied = std::io::copy(&mut input.take(prior.bytes), file)
                .map_err(|_| CacheError::Filesystem)?;
            if copied == prior.bytes {
                part.bytes = copied;
                part.etag = prior.etag;
                part.total = prior.total;
            } else {
                reset(file, part)?;
            }
        }
        // claim transfers the validated predecessor's file to this holder.
        if let Err(error) = fs::remove_file(prior.path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(CacheError::Filesystem);
        }
    }
    Ok(())
}

pub(super) struct PartFile {
    name: String,
    pub holder: String,
    pub file: tempfile::NamedTempFile,
    pub part: Part,
}

impl PartFile {
    pub(super) fn claim(
        leg: &Leg<'_>,
        name: &str,
        url: &str,
        reuse: bool,
        resume_tsv: bool,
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
        let path = file.path().to_string_lossy().into_owned();
        let lease = crate::cache::now().saturating_add(
            i64::try_from(leg.fetch.config.sync_budget.as_secs())
                .unwrap_or(i64::MAX)
                .saturating_add(1),
        );
        let prior = match cache.claim(name, url, &holder, &path, lease, leg.budget()) {
            Err(CacheError::Busy) if cache.syncing(name, leg.budget())? => {
                return Err(leg.failure(Reason::Syncing, None).into());
            }
            result => result?,
        };
        let mut download = Self {
            name: name.to_owned(),
            holder,
            file,
            part: Part {
                path,
                bytes: 0,
                etag: None,
                total: None,
            },
        };
        resume(
            prior,
            &mut download.part,
            &mut download.file,
            reuse,
            resume_tsv,
        )?;
        Ok(download)
    }

    /// Release the lease, retaining the file only for a matching transfer.
    pub(super) fn finish(mut self, cache: &Cache, discard: bool) -> Result<(), RequestError> {
        let cleanup = Deadline::start(Duration::from_secs(1), None);
        if discard {
            cache.discard(&self.name, &self.holder, cleanup)?;
        } else if cache.retain(&self.name, &self.holder, &self.part, cleanup)? {
            self.file.disable_cleanup(true);
        }
        Ok(())
    }
}

impl Leg<'_> {
    pub(super) fn lost_transfer(&self, name: &str) -> Result<crate::SourceError, RequestError> {
        let active = self.bundle_cache()?.syncing(name, self.budget())?;
        let reason = if active {
            Reason::Syncing
        } else {
            Reason::Unavailable
        };
        Ok(self.failure(reason, None))
    }
}
