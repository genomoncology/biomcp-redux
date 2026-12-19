//! On-demand discovery and reading of EMA English product information and opinion summaries.
//!
//! Checked 2026-12-19:
//! - `https://www.ema.europa.eu/robots.txt` disallows only Drupal admin/core/profiles/user/search/
//!   media/oembed/README paths and allows `/en/medicines/`, `/en/documents/`, and
//!   `/*/documents/report/*.json$` with no `Crawl-delay`.
//! - `https://www.ema.europa.eu/en/about-us/about-website/legal-notice` permits commercial and
//!   non-commercial reproduction and distribution in whole or in part with EMA acknowledged as
//!   source, excluding content under third-party copyright.
//! - `https://www.ema.europa.eu/en/about-us/about-website/download-website-data-json-data-format`
//!   explicitly permits automated systems programmatically fetching documents or metadata.
use crate::fda_dsc::html::{attribute, visible};
use biodata::{Attribution, DrugId, DrugLabelReference, PublisherDate, Text};
use biomcp_fetch::{DocumentMedia, Freshness, Input, Leg, Read, RequestError, bad_reply};
use biomcp_types::{PdfText, Source, SourceNotice};

/// EMA's public website origin; document links outside this origin are ignored.
const SITE: &str = "https://www.ema.europa.eu";
/// Bounded HTML page size for one EMA medicine page (live EPAR pages reach ~300 KiB).
const MAX_PAGE_BYTES: u64 = 4 * 1024 * 1024;

/// Which EMA document a link on a medicine page represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    /// Annex I–III Product Information (containing the Summary of Product Characteristics).
    ProductInformation,
    /// Initial CHMP Summary of Opinion.
    SummaryOfOpinion,
    /// EMA refusal summary (Questions and answers on the refusal of marketing authorisation).
    RefusalSummary,
}

impl DocumentKind {
    /// Canonical section selector name for opinion/refusal documents.
    pub const fn selector_name(self) -> &'static str {
        match self {
            Self::ProductInformation => "product_information",
            Self::SummaryOfOpinion => "summary_of_opinion",
            Self::RefusalSummary => "refusal_summary",
        }
    }

    /// Plain-English description of this document kind.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ProductInformation => "European product information",
            Self::SummaryOfOpinion => "summary of opinion",
            Self::RefusalSummary => "refusal summary",
        }
    }
}

/// One English PDF document discovered on an EMA medicine page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentLink {
    /// Document kind as classified from EMA's markup and medicine status.
    pub kind: DocumentKind,
    /// Published English PDF URL on `www.ema.europa.eu`.
    pub url: Text,
    /// Visible title printed on the medicine page, when present.
    pub title: Option<Text>,
    /// EMA document reference number (such as `EMA/336104/2020`), when present.
    pub reference: Option<Text>,
    /// First published date stated beside the English PDF link.
    pub first_published: Option<PublisherDate>,
    /// Last updated date stated beside the English PDF link.
    pub last_updated: Option<PublisherDate>,
}

impl DocumentLink {
    /// Most recent date stated on the medicine page for this document.
    pub fn stated_date(&self) -> Option<&PublisherDate> {
        self.last_updated.as_ref().or(self.first_published.as_ref())
    }
}

/// English documents discovered on an EMA medicine page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MedicineDocuments {
    /// Current English EPAR Product Information PDF, when published.
    pub product_information: Option<DocumentLink>,
    /// Initial CHMP summary of opinion or refusal summary PDF, when published.
    pub opinion_summary: Option<DocumentLink>,
}

/// Fetch one EMA medicine page HTML from its published `medicine_url`.
pub fn fetch_medicine_page(
    leg: &Leg<'_>,
    medicine_url: &str,
) -> Result<(String, Option<i64>), RequestError> {
    if !on_site(medicine_url) {
        return Err(bad_reply(Source::Ema, None));
    }
    let endpoint = super::SPEC
        .download(medicine_url)?
        .bytes(MAX_PAGE_BYTES)
        .fresh(Freshness::Days(1));
    let read = Read::bytes().document_media(DocumentMedia::Html);
    let received = leg.call(&endpoint, Input::Params(&[]), read)?;
    let html = String::from_utf8(received.value.0).map_err(|_| bad_reply(Source::Ema, None))?;
    Ok((html, received.meta.fetched))
}

/// Download and read one EMA PDF with the bounded label-PDF page and size limits.
pub fn read_pdf(
    leg: &Leg<'_>,
    url: &Text,
) -> Result<(PdfText, biodata::DocumentText), RequestError> {
    crate::pdf::label(leg, &super::SPEC, url)
}

/// Disclose an EMA HTTP 4xx document refusal with its published URL and status.
pub fn pdf_refusal(url: &Text, error: &RequestError) -> Option<SourceNotice> {
    let (status, meaning) = crate::pdf::refused(error)?;
    Some(SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "EMA refused the download of {} with HTTP {status}{meaning} when BioMCP asked \
             for the PDF. Open the URL to check whether the document is still published.",
            url.as_str()
        )
        .into(),
        retry_after_seconds: None,
    })
}

/// Build the `DrugLabelReference` citing one EMA document's link, revision/reference and date.
pub fn reference(
    id: &DrugId,
    bundle_revision: Option<&Text>,
    doc: &DocumentLink,
) -> Result<DrugLabelReference, RequestError> {
    let bad = || bad_reply(Source::Ema, Some(200));
    let record_text = Text::new(&id.to_string()).map_err(|_| bad())?;
    let version = match doc.kind {
        DocumentKind::ProductInformation => bundle_revision.or(doc.reference.as_ref()).cloned(),
        DocumentKind::SummaryOfOpinion | DocumentKind::RefusalSummary => {
            doc.reference.clone().or_else(|| bundle_revision.cloned())
        }
    };
    let mut attribution = Attribution::new(Source::Ema.text());
    attribution.record = Some(record_text);
    attribution.version.clone_from(&version);
    attribution.published = doc.first_published.clone();
    attribution.url = Some(doc.url.clone());

    let mut label = DrugLabelReference::new(id.clone(), attribution);
    label.version = version;
    label.revised = doc.stated_date().cloned();
    label.url = Some(doc.url.clone());
    Ok(label)
}

/// Parse published English Product Information and initial opinion/refusal links from EMA HTML.
pub fn parse_medicine_page(
    html: &str,
    medicine_status: Option<&str>,
    opinion_status: Option<&str>,
) -> MedicineDocuments {
    let mut found = MedicineDocuments::default();
    for fragment in html.split("data-ema-document-type=\"").skip(1) {
        let Some((dtype, rest)) = fragment.split_once('"') else {
            continue;
        };
        if !matches!(dtype, "product-information" | "smop-initial") {
            continue;
        }
        let block = card_slice(rest);
        let title = extract_title(block);
        let reference = extract_reference(block);
        let Some((url, first_published, last_updated)) = extract_english_pdf(block) else {
            continue;
        };
        let kind = match dtype {
            "product-information" => DocumentKind::ProductInformation,
            _ => classify_opinion(medicine_status, opinion_status, title.as_deref()),
        };
        let link = DocumentLink {
            kind,
            url,
            title: title.and_then(|value| Text::new(&value).ok()),
            reference: reference.and_then(|value| Text::new(&value).ok()),
            first_published,
            last_updated,
        };
        match kind {
            DocumentKind::ProductInformation if found.product_information.is_none() => {
                found.product_information = Some(link);
            }
            DocumentKind::SummaryOfOpinion | DocumentKind::RefusalSummary
                if found.opinion_summary.is_none() =>
            {
                found.opinion_summary = Some(link);
            }
            _ => {}
        }
    }
    found
}

fn card_slice(rest: &str) -> &str {
    let next_wrapper = rest.find("ema-file-wrapper");
    let next_type = rest.find("data-ema-document-type=\"");
    let end = match (next_wrapper, next_type) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => rest.len(),
    };
    rest.get(..end).unwrap_or(rest)
}

fn classify_opinion(
    medicine_status: Option<&str>,
    opinion_status: Option<&str>,
    title: Option<&str>,
) -> DocumentKind {
    let refused_status = medicine_status.is_some_and(|s| s.eq_ignore_ascii_case("Refused"));
    let negative_opinion = opinion_status.is_some_and(|s| s.eq_ignore_ascii_case("Negative"));
    let refusal_title = title.is_some_and(|t| t.to_ascii_lowercase().contains("refusal"));
    if refused_status || negative_opinion || refusal_title {
        DocumentKind::RefusalSummary
    } else {
        DocumentKind::SummaryOfOpinion
    }
}

fn extract_title(block: &str) -> Option<String> {
    for part in block.split("<h5").skip(1) {
        let Some((tag, content)) = part.split_once('>') else {
            continue;
        };
        if !tag.contains("file-title") {
            continue;
        }
        let Some((inner, _)) = content.split_once("</h5>") else {
            continue;
        };
        let text = visible(inner);
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

fn extract_reference(block: &str) -> Option<String> {
    let (_, after) = block.split_once("reference-number")?;
    let (_, val_after) = after.split_once("class=\"value\"")?;
    let (_, content) = val_after.split_once('>')?;
    let (inner, _) = content.split_once("</span>")?;
    let text = visible(inner);
    (!text.is_empty()).then_some(text)
}

fn extract_english_pdf(
    block: &str,
) -> Option<(Text, Option<PublisherDate>, Option<PublisherDate>)> {
    for item in block.split("file-language-item").skip(1) {
        let end = item.find("file-translations").unwrap_or(item.len());
        let item = item.get(..end).unwrap_or(item);
        let is_english_lang = item.contains("lang=\"en\"");
        let Some(href) = first_pdf_href(item) else {
            continue;
        };
        let is_english_url = href.contains("/en/documents/") || href.ends_with("_en.pdf");
        if !is_english_lang && !is_english_url {
            continue;
        }
        let Some(full_url) = resolve_ema_pdf_url(href) else {
            continue;
        };
        let first_published = extract_date(item, "first-published");
        let last_updated = extract_date(item, "last-updated");
        return Some((full_url, first_published, last_updated));
    }
    None
}

fn first_pdf_href(fragment: &str) -> Option<&str> {
    for anchor in fragment.split("<a ").skip(1) {
        let Some((tag, _)) = anchor.split_once('>') else {
            continue;
        };
        let href = attribute(tag, "href").or_else(|| {
            tag.strip_prefix("href=\"")?
                .split_once('"')
                .map(|(value, _)| value)
        });
        if let Some(href) = href
            && href.to_ascii_lowercase().ends_with(".pdf")
        {
            return Some(href);
        }
    }
    None
}

/// Whether a link is on EMA's own host, not one whose name merely begins with it.
fn on_site(url: &str) -> bool {
    url.strip_prefix(SITE)
        .is_some_and(|path| path.starts_with('/'))
}

fn resolve_ema_pdf_url(href: &str) -> Option<Text> {
    let trimmed = href.trim();
    let full = if let Some(rest) = trimmed.strip_prefix('/') {
        format!("{SITE}/{rest}")
    } else if on_site(trimmed) {
        trimmed.to_owned()
    } else {
        return None;
    };
    Text::new(&full).ok()
}

fn extract_date(item: &str, class_name: &str) -> Option<PublisherDate> {
    let (_, after) = item.split_once(class_name)?;
    let (_, time_part) = after.split_once("<time")?;
    let (tag, content) = time_part.split_once('>')?;
    let (inner, _) = content.split_once("</time>")?;
    let text = visible(inner);
    if !text.is_empty() {
        let parsed = super::raw::date(&text);
        if parsed.date().is_some() {
            return Some(parsed);
        }
    }
    if let Some(dt) = attribute(tag, "datetime")
        && let Some(iso) = dt.get(..10)
        && let Ok(parsed) = iso.parse::<biodata::PartialDate>()
    {
        let label = if text.is_empty() { iso } else { text.as_str() };
        return Some(PublisherDate::read(label, Some(parsed)));
    }
    (!text.is_empty()).then(|| super::raw::date(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_product_information_and_initial_opinion_from_ema_html() {
        let html = r#"
        <div class="mt-4 ema-file-wrapper">
          <div data-ema-document-type="product-information" class="bcl-file">
            <h5 class="file-title">Darzalex : EPAR - Product Information</h5>
            <div class="file-language-item">
              <p lang="en"><a href="/en/documents/product-information/darzalex-epar-product-information_en.pdf">English</a></p>
              <div class="dates-metadata">
                <small class="first-published"><time datetime="2016-05-27T00:00:00Z">27/05/2016</time></small>
                <small class="last-updated"><time datetime="2026-07-21T15:24:00Z">21/07/2026</time></small>
              </div>
            </div>
            <div class="file-translations">
              <div class="file-language-item">
                <p lang="fr"><a href="/fr/documents/product-information/darzalex-epar-product-information_fr.pdf">French</a></p>
              </div>
            </div>
          </div>
        </div>
        <div class="mt-4 ema-file-wrapper">
          <div data-ema-document-type="smop-initial" class="bcl-file">
            <h5 class="file-title">CHMP summary of opinion for Darzalex</h5>
            <div class="file-metadata-row reference-number"><span class="value">EMA/CHMP/174469/2016</span></div>
            <div class="file-language-item">
              <p lang="en"><a href="/en/documents/smop-initial/chmp-summary-opinion-darzalex_en.pdf">English</a></p>
              <div class="dates-metadata">
                <small class="first-published"><time datetime="2016-04-01T02:00:00Z">01/04/2016</time></small>
              </div>
            </div>
          </div>
        </div>"#;
        let docs = parse_medicine_page(html, Some("Authorised"), None);
        let pi = docs
            .product_information
            .expect("expected product information link");
        assert_eq!(
            pi.url.as_str(),
            "https://www.ema.europa.eu/en/documents/product-information/darzalex-epar-product-information_en.pdf",
            "expected resolved English PI URL"
        );
        assert_eq!(
            pi.stated_date()
                .and_then(PublisherDate::date)
                .map(|d| d.to_string())
                .as_deref(),
            Some("2026-07-21"),
            "expected last_updated date to win over first_published"
        );
        let op = docs
            .opinion_summary
            .expect("expected initial summary of opinion link");
        assert_eq!(
            op.kind,
            DocumentKind::SummaryOfOpinion,
            "expected positive/initial summary kind"
        );
        assert_eq!(
            op.reference.as_ref().map(Text::as_str),
            Some("EMA/CHMP/174469/2016"),
            "expected EMA reference number"
        );
    }

    #[test]
    fn classifies_refusal_summary_and_ignores_other_document_types() {
        let html = r#"
        <div class="mt-4 ema-file-wrapper">
          <div data-ema-document-type="assessment-report" class="bcl-file">
            <h5 class="file-title">Refusal public assessment report</h5>
            <div class="file-language-item">
              <p lang="en"><a href="/en/documents/assessment-report/turalio-refusal_en.pdf">English</a></p>
            </div>
          </div>
        </div>
        <div class="mt-4 ema-file-wrapper">
          <div data-ema-document-type="smop-initial" class="bcl-file">
            <h5 class="file-title">Questions and answers on the refusal of the marketing authorisation for Turalio</h5>
            <div class="file-metadata-row reference-number"><span class="value">EMA/336104/2020</span></div>
            <div class="file-language-item">
              <p lang="en"><a href="/en/documents/smop-initial/questions-answers-refusal-turalio_en.pdf">English</a></p>
              <div class="dates-metadata">
                <small class="first-published"><time datetime="2020-06-26T12:00:00Z">26/06/2020</time></small>
              </div>
            </div>
          </div>
        </div>"#;
        let docs = parse_medicine_page(html, Some("Refused"), None);
        assert!(
            docs.product_information.is_none(),
            "refused medicine should not report product information"
        );
        let op = docs.opinion_summary.expect("expected refusal summary link");
        assert_eq!(
            op.kind,
            DocumentKind::RefusalSummary,
            "expected refusal summary classification"
        );
    }

    #[test]
    fn rejects_off_host_pdf_links() {
        let html = r#"
        <div class="mt-4 ema-file-wrapper">
          <div data-ema-document-type="product-information" class="bcl-file">
            <h5 class="file-title">Injected</h5>
            <div class="file-language-item">
              <p lang="en"><a href="https://evil.example/en/documents/fake_en.pdf">English</a></p>
            </div>
          </div>
        </div>"#;
        let docs = parse_medicine_page(html, Some("Authorised"), None);
        assert!(
            docs.product_information.is_none(),
            "off-host PDF links must be ignored"
        );
        assert!(
            resolve_ema_pdf_url("https://www.ema.europa.eu.evil.example/fake_en.pdf").is_none(),
            "a host that only begins with EMA's name must be ignored"
        );
    }
}
