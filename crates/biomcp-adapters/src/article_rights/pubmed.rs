//! PubMed abstracts follow source terms unless the record has explicit restrictions.
use crate::xml_element::Element;
use biodata::Pmid;
use biomcp_decode::BadReply;
fetch! {
use super::Licenses;
use super::pubmed_book::book_citations;
use crate::xml_element::descendants;
use biomcp_fetch::Leg;
use biomcp_types::Use;
}

#[cfg(feature = "fetch")]
/// Look licenses up before the source call, so a text check never waits on a
/// permit its own call holds.
pub(crate) fn lookup(leg: &Leg<'_>, ids: &[Pmid]) -> Licenses {
    if leg.disabled_use(Use::PerRecord) {
        super::licenses(leg, ids)
    } else {
        Licenses::default()
    }
}
/// Read back the marker the filter left on this record.
pub(crate) fn notice(
    root: &Element<'_>,
    id: Pmid,
) -> Result<Option<biomcp_types::WithheldArticleText>, BadReply> {
    Ok(match root.child("BioMcpTextWithheld")? {
        Some(_) => Some(super::withheld(id)),
        None => root
            .child("BioMcpTextUnchecked")?
            .map(|_| super::unchecked(id)),
    })
}
#[cfg(feature = "fetch")]
pub(crate) fn filter(leg: &Leg<'_>, body: &[u8], licenses: &Licenses) -> Result<Vec<u8>, BadReply> {
    let xml = std::str::from_utf8(body).map_err(|_| BadReply)?;
    let books_filtered = book_citations(xml)?;
    if !leg.disabled_use(Use::PerRecord) {
        return Ok(books_filtered.into_owned().into_bytes());
    }
    let xml = books_filtered.as_ref();
    let articles = descendants(xml, "PubmedArticle")?;
    let mut filtered = xml.to_owned();
    for article in articles {
        let id = article
            .value(&["MedlineCitation", "PMID"])?
            .as_deref()
            .and_then(super::policy::parse_pmid);
        let license = id.and_then(|id| licenses.get(id));
        let permitted = super::permitted(license, true);
        let unchecked = id.is_some_and(|id| licenses.unchecked(id));
        if permitted && !unchecked {
            continue;
        }
        let mut replacement = article.0.to_owned();
        if !permitted {
            for name in ["Abstract", "OtherAbstract"] {
                for text in descendants(article.0, name)? {
                    replacement = replacement.replace(text.0, "");
                }
            }
        }
        // A restricted citation need not have an abstract. Keep evidence of removal
        // alongside the existing policy marker, even when replaying filtered XML.
        if replacement != article.0
            && let Some(license) = license
            && article.child("BioMcpAbstractRemoved")?.is_none()
        {
            let closing = replacement.rfind("</PubmedArticle").ok_or(BadReply)?;
            replacement.insert_str(
                closing,
                &format!("<BioMcpAbstractRemoved>{license}</BioMcpAbstractRemoved>"),
            );
        }
        // A refusal already on a cached record stands; repeat reads add nothing.
        if article.child("BioMcpTextWithheld")?.is_none() {
            let marker = if unchecked {
                "<BioMcpTextUnchecked/>"
            } else {
                "<BioMcpTextWithheld/>"
            };
            let closing = replacement.rfind("</PubmedArticle").ok_or(BadReply)?;
            replacement.insert_str(closing, marker);
        }
        filtered = filtered.replacen(article.0, &replacement, 1);
    }
    // Keep all citation records, including those with no readable abstract.
    Element::root(&filtered, "PubmedArticleSet")?;
    Ok(filtered.into_bytes())
}
