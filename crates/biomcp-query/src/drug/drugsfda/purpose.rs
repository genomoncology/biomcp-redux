//! Submission-owned letter evidence; never borrow indication wording from a product label.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{drugsfda, pdf};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugFdaDocument, DrugFdaSubmission, DrugFdaSupplementPurpose, Source, SourceNotice,
};

pub(super) fn enrich(
    cx: &Ctx<'_>,
    records: &mut [DrugFdaSubmission],
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let leg = cx.fetch.leg(&drugsfda::DOCUMENTS, deadline).fresh(cx.fresh);
    let mut incomplete = false;
    let mut notices = Vec::new();
    for row in records.iter_mut().filter(|row| {
        row.event
            .kind
            .as_ref()
            .is_some_and(|v| v.as_str() == "SUPPL")
            && row
                .submission_class_code
                .as_ref()
                .is_some_and(|v| v.as_str() == "EFFICACY")
    }) {
        let purpose = read(&leg, row, &mut notices)?;
        incomplete |= matches!(purpose, DrugFdaSupplementPurpose::Unavailable { .. });
        row.supplement_purpose = Some(purpose);
    }
    let report = leg.finish();
    let document_failed = !report.failures.is_empty();
    let report = status::source(Source::Drugsfda, report, None);
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Drugsfda)
    {
        source.notices.extend(report.notices);
        for notice in notices {
            if !source.notices.contains(&notice) {
                source.notices.push(notice);
            }
        }
        if document_failed {
            source.notices.push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
                message: "Approval history was read; some supplement letters could not be read. Each affected row reports its document failure.".into(),
                retry_after_seconds: None,
            });
        }
    }
    if incomplete {
        status::item(out, true, false, true);
    }
    Ok(())
}

/// Why a letter in `state` gave no text to search, when it gave none.
fn unread(state: biomcp_types::PdfTextState) -> Option<&'static str> {
    Some(match state {
        biomcp_types::PdfTextState::Garbled => {
            "The linked FDA letter's text could not be decoded (it reads as gibberish); its supplement purpose is unavailable."
        }
        biomcp_types::PdfTextState::Refused => {
            "The linked FDA letter could not be read safely within BioMCP's memory or time limit; its supplement purpose is unavailable."
        }
        biomcp_types::PdfTextState::Unsupported => {
            "The linked FDA letter requires a password or uses an unsupported PDF feature. Its supplement purpose is unavailable."
        }
        biomcp_types::PdfTextState::Damaged => {
            "The linked FDA letter's PDF is damaged and was not read; its supplement purpose is unavailable."
        }
        _ => return None,
    })
}

fn newest_letter(row: &DrugFdaSubmission) -> Option<&DrugFdaDocument> {
    row.application_docs
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter(|doc| doc.r#type.as_ref().is_some_and(|v| v.as_str() == "Letter"))
        .max_by_key(|doc| {
            (
                doc.date
                    .as_ref()
                    .and_then(biodata::PublisherDate::date)
                    .map(|date| (date.year(), date.month(), date.day())),
                doc.id.as_str(),
            )
        })
}

fn read(
    leg: &biomcp_fetch::Leg<'_>,
    row: &DrugFdaSubmission,
    notices: &mut Vec<SourceNotice>,
) -> Result<DrugFdaSupplementPurpose, RequestError> {
    let Some((document, url)) =
        newest_letter(row).and_then(|doc| doc.url.as_ref().map(|url| (doc, url)))
    else {
        return Ok(unavailable(
            "No FDA approval letter is linked to this supplement.",
            None,
            Some(biomcp_types::Reason::NotFound),
        ));
    };
    let extracted = match document.text.as_ref() {
        Some(text) => Ok(text.clone()),
        None => pdf::read(leg, &drugsfda::DOCUMENTS, url, 0),
    };
    let pdf = match extracted {
        Ok(pdf) => pdf,
        Err(error @ RequestError::Source(_)) => {
            return Ok(unavailable(
                "The linked FDA letter could not be read; its supplement purpose is unavailable.",
                Some(document),
                status::reason(error),
            ));
        }
        Err(RequestError::Input(
            biomcp_fetch::InputError::Host | biomcp_fetch::InputError::Path,
        )) => {
            return Ok(unavailable(
                "The linked FDA letter URL was rejected; its supplement purpose is unavailable.",
                Some(document),
                Some(biomcp_types::Reason::Rejected),
            ));
        }
        Err(error) => return Err(error),
    };
    if let Some(message) = unread(pdf.state) {
        return Ok(unavailable(message, Some(document), None));
    }
    let text = pdf.text.as_ref().map_or("", |t| t.as_str().trim());
    // A scan can leave only a later page's running header and instructions.
    let mut opening = text.split_whitespace().take(6);
    let missing_first = opening.any(|w| w == "Page")
        && opening
            .next()
            .is_some_and(|n| n.parse::<u32>().is_ok_and(|page| page > 1));
    if text.is_empty() || missing_first {
        return Ok(unavailable(
            "The linked FDA letter could not be read; its supplement purpose is unavailable.",
            Some(document),
            Some(biomcp_types::Reason::Unsupported),
        ));
    }
    Ok(if let Some(text) = purpose(text, row) {
        match biodata::Text::from_source(&text) {
            Ok(text) => {
                if pdf.private_symbol
                    && text.as_str().chars().any(pdf::is_private_use)
                    && let Some(notice) = pdf::missing_notice(&pdf)
                {
                    notices.push(notice);
                }
                DrugFdaSupplementPurpose::Stated {
                    purpose: biodata::DrugFdaLetterPurpose::new(
                        text,
                        document.id.clone(),
                        url.clone(),
                    ),
                }
            }
            Err(_) => unavailable(
                "The linked FDA letter purpose could not be represented as source text.",
                Some(document),
                Some(biomcp_types::Reason::BadReply),
            ),
        }
    } else {
        unavailable(
            "No complete supplement-purpose statement could be read from the linked FDA letter; no indication was inferred.",
            Some(document),
            Some(biomcp_types::Reason::NotStated),
        )
    })
}

fn unavailable(
    message: &'static str,
    document: Option<&DrugFdaDocument>,
    reason: Option<biomcp_types::Reason>,
) -> DrugFdaSupplementPurpose {
    DrugFdaSupplementPurpose::Unavailable {
        message: message.into(),
        letter: {
            let mut record = biodata::DrugFdaLetterReference::default();
            record.document_id = document.map(|d| d.id.clone());
            record.url = document.and_then(|d| d.url.clone());
            record
        },
        reason,
    }
}

fn purpose(text: &str, row: &DrugFdaSubmission) -> Option<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (heading, body) = text.split_once("Please refer").unwrap_or((&text, &text));
    let compact = heading.replace(' ', "");
    let pairs = headers(&compact);
    let app = row.event.record.to_string();
    let id = format!("{:0>3}", row.submission_number.as_str());
    if !pairs.contains(&(app.as_str(), id.as_str())) {
        return None;
    }
    let markers = [
        " APPROVAL & LABELING",
        " APPROVAL AND LABELING",
        " We have completed",
    ];
    let end = markers.iter().filter_map(|m| body.find(m)).min();
    let passage = match body.split_once(" is licensed for the following indications:") {
        Some((before, _)) if end.is_none_or(|e| e > before.len()) => {
            before.get(..=before.rfind(". ")?)?
        }
        _ => body.get(..end?)?,
    };
    if pairs.len() == 1 {
        statement(passage)
    } else {
        shared(passage, &pairs, &id).map(|q| owned_passage(q, &pairs, &id))
    }
    .map(str::to_owned)
}

// Read consecutive heading pairs, carrying the application across “and S-002”,
// commas and slashes. A repeated pair for another strength is still one owner.
fn headers(heading: &str) -> Vec<(&str, &str)> {
    let mut pairs = Vec::new();
    let mut app = "";
    let mut tail = heading;
    let kinds = ["ANDA", "NDA", "BLA"];
    while !tail.is_empty() {
        if let Some((before, after)) = tail.split_once('/') {
            let prefix = before.trim_end_matches(|c: char| c.is_ascii_digit());
            if let Some(kind) = kinds.iter().find(|k| prefix.ends_with(**k))
                && (app.is_empty() || prefix.trim_start_matches('s') == *kind)
            {
                app = before.split_at(prefix.len() - kind.len()).1;
                tail = after;
            } else if app.is_empty() {
                tail = after;
                continue;
            }
        }
        if app.is_empty() {
            break;
        }
        let raw = tail.trim_start_matches(['S', '-']);
        let rest = raw.trim_start_matches(|c: char| c.is_ascii_digit());
        let (id, _) = raw.split_at(raw.len() - rest.len());
        if id.is_empty() {
            break;
        }
        if !pairs.contains(&(app, id)) {
            pairs.push((app, id));
        }
        tail = rest.trim_start_matches([',', ';', '&', '/']);
        tail = tail.strip_prefix("and").unwrap_or(tail);
    }
    pairs
}

fn statement(text: &str) -> Option<&str> {
    text.match_indices('T').find_map(|(i, _)| {
        let candidate = text.get(i..)?;
        let subject = candidate
            .strip_prefix("This ")
            .or_else(|| candidate.strip_prefix("These "))?;
        let nouns = ["supplement", "application", "sNDA", "sBLA", "sANDA"];
        let mut words = subject.split(". ").next()?.split_whitespace().take(4);
        words
            .any(|w| w == "supplemental" || nouns.contains(&w.trim_end_matches(['s', ',', ':'])))
            .then_some(candidate)
    })
}

// Page headers repeat the heading numbers even inside a numbered passage.
fn names(sentence: &str, id: &str) -> bool {
    let labels = [
        "S-",
        "Supplement ",
        "supplement ",
        "sNDA ",
        "sBLA ",
        "application ",
        "Application ",
    ];
    let mentions = |text: &str| {
        labels.into_iter().any(|label| {
            text.split(label).skip(1).any(|tail| {
                let number = tail
                    .trim_start_matches('-')
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap_or_default();
                !number.is_empty() && number.trim_start_matches('0') == id.trim_start_matches('0')
            })
        })
    };
    let mut parts = sentence.split("Reference ID:");
    parts.next().is_some_and(mentions)
        || parts.any(|part| mentions(part.split_once("Page ").map_or(part, |(_, rest)| rest)))
}

// Keep joint statements. A later sentence belongs elsewhere only if it
// names another heading number without the selected one.
fn owned_passage<'a>(quote: &'a str, pairs: &[(&str, &str)], id: &str) -> &'a str {
    let mut starts = quote
        .match_indices(' ')
        .filter_map(|(i, _)| {
            let next = quote.get(i + 1..)?;
            (quote.get(..i)?.ends_with(['.', '”', ')'])
                && (next.starts_with(|c: char| c.is_ascii_uppercase())
                    || next.starts_with(['“', '•'])
                    || next.starts_with("sNDA")
                    || next.starts_with("sBLA")))
            .then_some(i + 1)
        })
        .peekable();
    while let Some(start) = starts.next() {
        let end = starts.peek().copied().unwrap_or(quote.len());
        if let Some(sentence) = quote.get(start..end)
            && pairs.iter().any(|(_, n)| *n != id && names(sentence, n))
            && !names(sentence, id)
        {
            return quote
                .get(..start)
                .unwrap_or(quote)
                .trim_end_matches([' ', '•']);
        }
    }
    quote
}

// These paragraphs can switch topics even when both numbers recur.
fn section(text: &str) -> &str {
    [". Prior Approval ", ". We ", ". The purpose ", ". The S-"]
        .into_iter()
        .filter_map(|marker| text.find(marker))
        .min()
        .and_then(|end| text.get(..=end))
        .unwrap_or(text)
}

fn numbered<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    let number = format!("S-{id}");
    let label = format!("Supplement {id} ");
    let colon = format!("{number}: ");
    let standalone = format!("{number} ");
    for (i, _) in text.match_indices(['S', 'T', 'P', '“']) {
        let part = text.get(i..)?;
        if let Some(rest) = part
            .strip_prefix(&label)
            .or_else(|| part.strip_prefix(&colon))
        {
            return statement(section(rest));
        }
        let before = text.get(..i)?;
        if part.starts_with(&standalone) && before.trim_end().ends_with(['.', ':', '•']) {
            return Some(section(part));
        }
        let title = ["This ", "These ", "The "]
            .iter()
            .find_map(|prefix| part.strip_prefix(prefix))
            .unwrap_or(part);
        if !title.starts_with("Prior Approval ") && !title.starts_with("“Prior Approval” ") {
            continue;
        }
        let block = section(part);
        let subject = block.split(". ").next()?;
        let owner = subject.split(':').next()?;
        if (subject.contains(&format!("({number})")) && !subject.contains('•'))
            || owner.contains(&format!(" {number} "))
            || owner.contains(&format!("/{number} "))
            || owner.ends_with(&format!(" {number}."))
            || owner.contains(&format!("sBLA {id} "))
            || owner.contains(&format!("supplement {id} "))
        {
            return Some(block);
        }
    }
    None
}

fn shared<'a>(text: &'a str, pairs: &[(&str, &str)], id: &str) -> Option<&'a str> {
    if pairs.iter().filter(|(_, n)| *n == id).count() == 1 {
        if let Some(quote) = numbered(text, id) {
            return Some(quote);
        }
        let changes = format!(" The changes for S-{id} ");
        if let Some((intro, rest)) = text.split_once(&changes) {
            let first = !intro.contains(" The changes for S-");
            let prefix = if first { statement(intro)?.len() } else { 0 };
            return text
                .get(intro.len() - prefix..intro.len() + changes.len() + section(rest).len())
                .map(str::trim);
        }
    }
    // A common statement across formulations cannot be divided by the
    // position of a number or indication in a list.
    let quote = statement(text)?;
    let (first, _) = pairs.first()?;
    let separate = ["S-", "Supplement ", "respectively", "•", "indications:"];
    (pairs.iter().any(|(a, _)| a != first) && !separate.iter().any(|m| quote.contains(m)))
        .then_some(quote)
}
