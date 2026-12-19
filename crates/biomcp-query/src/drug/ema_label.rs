//! On-demand reading and searching of EMA European product information and opinion summaries.
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::ema::documents::{self, DocumentKind, DocumentLink, MedicineDocuments};
use biomcp_adapters::ema::smpc::{self, ParsedProductInfo, ParsedSection, Selector};
use biomcp_adapters::{ema, received_date};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugHeader, DrugLabel, DrugLabelText, PdfText, PdfTextState, Reason, ReplyBody,
    Request, Section, Source, SourceStatus, StepKind,
};

const SOURCE: Source = Source::Ema;
const FIND_PART_OVERHEAD: usize = 700;

/// Read EMA label sections for one or more queries sharing the same EMA product number.
pub(super) fn get_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let multi = queries.len() > 1;
    let mut left = cx.label_bytes;
    let outcomes = queries
        .chunk_by(|a, b| a.input() == b.input())
        .flat_map(|group| read_group(cx, group, deadline, multi, &mut left))
        .collect();
    command.finish(deadline.remaining());
    outcomes
}

/// Cached PDF reads within one call so comma-separated headings read each PDF at most once.
struct LoadedDocs<'a> {
    leg: &'a Leg<'a>,
    record: &'a ema::MedicineRecord,
    docs: MedicineDocuments,
    page_fetched: Option<i64>,
    pi: Option<Result<LoadedPdf, RequestError>>,
    opinion: Option<Result<LoadedPdf, RequestError>>,
}

struct LoadedPdf {
    doc: DocumentLink,
    status: PdfText,
    text: biodata::DocumentText,
    parsed: Option<ParsedProductInfo>,
}

impl LoadedDocs<'_> {
    fn load_pi(&mut self) -> Option<&Result<LoadedPdf, RequestError>> {
        let doc = self.docs.product_information.clone()?;
        if self.pi.is_none() {
            let loaded = documents::read_pdf(self.leg, &doc.url).map(|(status, text)| {
                let parsed = status
                    .state
                    .readable()
                    .then(|| smpc::parse_smpc(text.as_str()));
                LoadedPdf {
                    doc,
                    status,
                    text,
                    parsed,
                }
            });
            self.pi = Some(loaded);
        }
        self.pi.as_ref()
    }

    fn load_opinion(&mut self) -> Option<&Result<LoadedPdf, RequestError>> {
        let doc = self.docs.opinion_summary.clone()?;
        if self.opinion.is_none() {
            let loaded = documents::read_pdf(self.leg, &doc.url).map(|(status, text)| LoadedPdf {
                doc,
                status,
                text,
                parsed: None,
            });
            self.opinion = Some(loaded);
        }
        self.opinion.as_ref()
    }
}

fn read_group(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    deadline: Deadline<'_>,
    multi: bool,
    left: &mut usize,
) -> Vec<Outcome> {
    let Some(first) = queries.first() else {
        return Vec::new();
    };
    if !first.supports_sections() {
        return queries
            .iter()
            .map(|q| super::unsupported(q.source(), empty(q)))
            .collect();
    }
    let id = match first.native_input() {
        Ok(id) => id,
        Err(_) => {
            return queries
                .iter()
                .map(|q| super::rejected_input(q.source(), "input", empty(q)))
                .collect();
        }
    };
    let leg = cx.fetch.leg(&ema::SPEC, deadline).fresh(cx.fresh);
    let mapped = match ema::medicine(&leg, &id) {
        Ok(mapped) => mapped,
        Err(error) => {
            let report = status::source(SOURCE, leg.finish(), Some(error));
            return failed_all(queries, &report, error, None);
        }
    };
    let Some(record) = mapped.value.clone() else {
        let report = status::source(SOURCE, leg.finish(), None);
        return absent_all(queries, &mapped, &report);
    };
    let Some(medicine_url) = record.medicine_url.as_ref() else {
        let report = status::source(SOURCE, leg.finish(), None);
        return queries
            .iter()
            .map(|q| no_medicine_url(q, &record, &mapped, &report))
            .collect();
    };
    let (html, page_fetched) = match documents::fetch_medicine_page(&leg, medicine_url.as_str()) {
        Ok(page) => page,
        Err(error) => {
            let report = status::source(SOURCE, leg.finish(), Some(error));
            return failed_all(queries, &report, error, None);
        }
    };
    let docs = documents::parse_medicine_page(
        &html,
        record.medicine_status.as_ref().map(biodata::Text::as_str),
        record.opinion_status.as_ref().map(biodata::Text::as_str),
    );
    let mut loaded = LoadedDocs {
        leg: &leg,
        record: &record,
        docs,
        page_fetched,
        pi: None,
        opinion: None,
    };
    let parts = answer_group(queries, &mut loaded, cx.fresh, multi, left, &mapped);
    let ok_report = status::source(SOURCE, leg.finish(), None);
    parts
        .into_iter()
        .map(|(mut out, err, refused_url)| {
            finalize_outcome(&mut out, &ok_report, err, refused_url.as_ref());
            out
        })
        .collect()
}

fn absent_all(
    queries: &[DrugGet],
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
    report: &biomcp_types::SourceOutcome,
) -> Vec<Outcome> {
    queries
        .iter()
        .map(|q| {
            let mut out = empty(q);
            out.include_refusals(mapped.refusals);
            out.problems.extend(mapped.problems.iter().cloned());
            out.sources.push(report.clone());
            status::item(&mut out, false, false, false);
            out
        })
        .collect()
}

fn answer_group(
    queries: &[DrugGet],
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    multi: bool,
    left: &mut usize,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
) -> Vec<(Outcome, Option<RequestError>, Option<biodata::Text>)> {
    let mut parts = Vec::with_capacity(queries.len());
    for query in queries {
        let budget = if multi && !query.label_find().is_empty() {
            left.saturating_sub(FIND_PART_OVERHEAD)
        } else {
            *left
        };
        let (part, err, refused_url) = answer_one(query, loaded, fresh, budget, mapped);
        *left = left.saturating_sub(used_bytes(&part, query));
        parts.push((part, err, refused_url));
    }
    parts
}

fn finalize_outcome(
    out: &mut Outcome,
    base: &biomcp_types::SourceOutcome,
    error: Option<RequestError>,
    refused_url: Option<&biodata::Text>,
) {
    let mut report = base.clone();
    if let Some(err) = error {
        report.set_status(SourceStatus::Failed(status::reason(err)));
        if let Some(url) = refused_url
            && let Some(notice) = documents::pdf_refusal(url, &err)
        {
            report.notices.push(notice);
        }
    }
    if let Some(existing) = out.sources.iter_mut().find(|s| s.source == SOURCE) {
        let notices = std::mem::take(&mut existing.notices);
        report.notices.extend(notices);
        *existing = report;
    } else {
        out.sources.push(report);
    }
    if let Some(err) = error {
        out.local = status::local(err);
        status::item(out, false, true, false);
    }
    sync_step(out);
}

fn failed_all(
    queries: &[DrugGet],
    report: &biomcp_types::SourceOutcome,
    error: RequestError,
    refused_url: Option<&biodata::Text>,
) -> Vec<Outcome> {
    queries
        .iter()
        .map(|q| {
            let mut out = empty(q);
            finalize_outcome(&mut out, report, Some(error), refused_url);
            out
        })
        .collect()
}

fn no_medicine_url(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
    report: &biomcp_types::SourceOutcome,
) -> Outcome {
    let mut out = empty(query);
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems.iter().cloned());
    out.sources.push(report.clone());
    let hint = format!(
        "No European product information or summary of opinion is published: EMA's record for {} lists no medicine page URL.",
        medicine_name(&record.header)
    );
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        Box::default(),
        parse_hint(&hint),
    );
    status::item(&mut out, true, false, false);
    out
}

fn answer_one(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
) -> (Outcome, Option<RequestError>, Option<biodata::Text>) {
    let mut out = empty(query);
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems.iter().cloned());
    out.sources
        .push(biomcp_adapters::registry::outcome(SOURCE, SourceStatus::Ok));
    if loaded.docs.product_information.is_none() && loaded.docs.opinion_summary.is_none() {
        none_published(query, loaded.record, &mut out);
        return (out, None, None);
    }
    let (err, refused_url) = match query
        .label_section()
        .map(|s| smpc::parse_selector(s.as_str()))
    {
        Some(Selector::Opinion) => answer_opinion(query, loaded, fresh, budget, false, &mut out),
        Some(Selector::Refusal) => answer_opinion(query, loaded, fresh, budget, true, &mut out),
        Some(Selector::Smpc(asked)) => answer_smpc(query, loaded, asked, fresh, budget, &mut out),
        None => answer_bare(query, loaded, fresh, budget, &mut out),
    };
    (out, err, refused_url)
}

fn none_published(query: &DrugGet, record: &ema::MedicineRecord, out: &mut Outcome) {
    let status_note = format_status(record);
    let page_note = record
        .medicine_url
        .as_ref()
        .map(|u| format!(" Page: {}.", u.as_str()))
        .unwrap_or_default();
    let hint = format!(
        "No European product information or summary of opinion is published on EMA's medicine page for {}{status_note}.{page_note}",
        medicine_name(&record.header)
    );
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        Box::default(),
        parse_hint(&hint),
    );
    status::item(out, true, false, false);
}

fn answer_bare(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    if loaded.docs.product_information.is_none() {
        return answer_opinion(query, loaded, fresh, budget, false, out);
    }
    let pi_url = loaded
        .docs
        .product_information
        .as_ref()
        .map(|d| d.url.clone());
    let opinion_selector = loaded
        .docs
        .opinion_summary
        .as_ref()
        .map(|d| d.kind.selector_name());
    let opinion_url = loaded.docs.opinion_summary.as_ref().map(|d| d.url.clone());
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let Some(res) = loaded.load_pi() else {
        none_published(query, &record, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), pi_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    let Some(parsed) = pdf.parsed.as_ref().filter(|p| !p.sections.is_empty()) else {
        no_smpc_headings(query, &record.header, &pdf.doc, out);
        return (None, None);
    };
    status::pdf_item(out, SOURCE, &pdf.status);
    if !query.label_find().is_empty() {
        let res = find_all_smpc(query, &record, pdf, parsed, fetched, budget, out);
        return match res {
            Ok(()) => (None, None),
            Err(error) => (Some(error), None),
        };
    }
    let sections = all_headings(parsed, opinion_selector);
    let hint = bare_pi_hint(&record, &pdf.doc, opinion_selector, opinion_url.as_ref());
    out.body = label_body(
        query,
        record.header,
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        parse_hint(&hint),
    );
    (None, None)
}

fn answer_smpc(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    asked: &str,
    fresh: bool,
    budget: usize,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let opinion = loaded.docs.opinion_summary.clone();
    if loaded.docs.product_information.is_none() {
        no_pi_yet(query, &record, opinion.as_ref(), fresh, out);
        return (None, None);
    }
    let pi_url = loaded
        .docs
        .product_information
        .as_ref()
        .map(|d| d.url.clone());
    let Some(res) = loaded.load_pi() else {
        no_pi_yet(query, &record, opinion.as_ref(), fresh, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), pi_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    let Some(parsed) = pdf.parsed.as_ref().filter(|p| !p.sections.is_empty()) else {
        no_smpc_headings(query, &record.header, &pdf.doc, out);
        return (None, None);
    };
    status::pdf_item(out, SOURCE, &pdf.status);
    let Some(section) = parsed.get(asked) else {
        let sections = all_headings(parsed, opinion.as_ref().map(|o| o.kind.selector_name()));
        let hint = format!(
            "{}'s European product information has no {asked} section; sections lists the sections it has, and label_section (--label-section on the command line) reads one.",
            medicine_name(&record.header)
        );
        out.body = label_body(
            query,
            record.header,
            Section::Empty {
                source: SOURCE,
                record: None,
            },
            sections,
            parse_hint(&hint),
        );
        return (None, None);
    };
    let res = render_section(
        query,
        &record,
        &pdf.doc,
        section,
        (fetched, fresh, budget),
        out,
    );
    match res {
        Ok(()) => (None, None),
        Err(error) => (Some(error), None),
    }
}

fn answer_opinion(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    require_refusal: bool,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let has_pi = loaded.docs.product_information.is_some();
    let op_meta = loaded.docs.opinion_summary.clone();
    let missing_refusal = require_refusal
        && op_meta
            .as_ref()
            .is_none_or(|d| d.kind != DocumentKind::RefusalSummary);
    if op_meta.is_none() || missing_refusal {
        missing_opinion(query, &record, op_meta.as_ref(), require_refusal, out);
        return (None, None);
    }
    let op_url = op_meta.as_ref().map(|d| d.url.clone());
    let Some(res) = loaded.load_opinion() else {
        none_published(query, &record, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), op_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    status::pdf_item(out, SOURCE, &pdf.status);
    match render_opinion(query, &record, pdf, has_pi, (fetched, fresh, budget), out) {
        Ok(()) => (None, None),
        Err(error) => (Some(error), None),
    }
}

fn missing_opinion(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    op_meta: Option<&DocumentLink>,
    require_refusal: bool,
    out: &mut Outcome,
) {
    let kind_name = if require_refusal {
        "refusal summary"
    } else {
        "summary of opinion"
    };
    let extra = op_meta
        .map(|d| format!(" EMA publishes a {} instead.", d.kind.selector_name()))
        .unwrap_or_default();
    let hint = format!(
        "No {kind_name} is published on EMA's medicine page for {}.{}",
        medicine_name(&record.header),
        extra
    );
    let sections = op_meta
        .and_then(|d| d.kind.selector_name().parse().ok())
        .into_iter()
        .collect();
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        parse_hint(&hint),
    );
    status::item(out, true, false, false);
}

fn render_opinion(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    pdf: &LoadedPdf,
    has_pi: bool,
    (fetched, fresh, budget): (Option<i64>, bool, usize),
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let parts = vec![pdf.text.as_str().trim().to_owned()];
    let heading = pdf.doc.kind.selector_name();
    let reference =
        documents::reference(&record.header.id, record.revision_number.as_ref(), &pdf.doc)?;
    let mut data = if !query.label_find().is_empty() {
        smpc::find_in_parts(reference, heading, &parts, query.label_find(), budget)?
    } else {
        let offset = query.section_offset().unwrap_or(0);
        let limit = query.section_limit().unwrap_or(50);
        smpc::page_section(reference, heading, &parts, offset, limit, budget)?
    };
    data.retrieved = received_date(fetched);
    if query.label_find().is_empty() {
        attach_page_next(query, fresh, &data, out);
    }
    let hint = if !has_pi {
        let status_note = format_status(record);
        Some(format!(
            "No European product information (SmPC) is published yet for {}{status_note}; showing EMA's {} ({}).",
            medicine_name(&record.header),
            pdf.doc.kind.label(),
            pdf.doc.url.as_str()
        ))
    } else {
        no_room_hint(&data)
    };
    let sections = heading.parse().ok().into_iter().collect();
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Data {
            source: SOURCE,
            data,
        },
        sections,
        hint.as_deref().and_then(parse_hint),
    );
    Ok(())
}

fn render_section(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    doc: &DocumentLink,
    section: &ParsedSection,
    (fetched, fresh, budget): (Option<i64>, bool, usize),
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let reference = documents::reference(&record.header.id, record.revision_number.as_ref(), doc)?;
    let mut data = if !query.label_find().is_empty() {
        smpc::find_in_parts(
            reference,
            &section.heading,
            &section.parts,
            query.label_find(),
            budget,
        )?
    } else {
        let offset = query.section_offset().unwrap_or(0);
        let limit = query.section_limit().unwrap_or(50);
        smpc::page_section(
            reference,
            &section.heading,
            &section.parts,
            offset,
            limit,
            budget,
        )?
    };
    data.retrieved = received_date(fetched);
    if query.label_find().is_empty() {
        attach_page_next(query, fresh, &data, out);
    }
    let hint = no_room_hint(&data).or_else(|| non_authorised_hint(record, doc));
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Data {
            source: SOURCE,
            data,
        },
        Box::default(),
        hint.as_deref().and_then(parse_hint),
    );
    Ok(())
}

fn find_all_smpc(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    pdf: &LoadedPdf,
    parsed: &ParsedProductInfo,
    fetched: Option<i64>,
    budget: usize,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let mut matched: Option<DrugLabelText> = None;
    let mut readable: Option<DrugLabelText> = None;
    let mut other_sections = Vec::new();
    for section in parsed.searchable_sections() {
        let reference =
            documents::reference(&record.header.id, record.revision_number.as_ref(), &pdf.doc)?;
        let data = smpc::find_in_parts(
            reference,
            &section.heading,
            &section.parts,
            query.label_find(),
            budget,
        )?;
        if data.search.as_ref().is_some_and(|s| s.matched) {
            if matched.is_some() {
                if let Ok(h) = section.heading.parse() {
                    other_sections.push(h);
                }
            } else {
                matched = Some(data);
            }
        } else if readable.is_none() {
            readable = Some(data);
        }
    }
    let hint = match (matched.is_some(), other_sections.is_empty()) {
        (false, _) => Some("No matches in the European product information sections."),
        (true, false) => Some("Use label_section to read other matches."),
        (true, true) => None,
    };
    let label = match matched.or(readable) {
        Some(mut data) => {
            data.retrieved = received_date(fetched);
            Section::Data {
                source: SOURCE,
                data,
            }
        }
        None => Section::Empty {
            source: SOURCE,
            record: None,
        },
    };
    out.body = label_body(
        query,
        record.header.clone(),
        label,
        other_sections.into(),
        hint.and_then(parse_hint),
    );
    Ok(())
}

fn no_pi_yet(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    opinion: Option<&DocumentLink>,
    fresh: bool,
    out: &mut Outcome,
) {
    let status_note = format_status(record);
    let (sections, hint) = if let Some(op) = opinion {
        let sel = op.kind.selector_name();
        if let Some(heading) = crate::next::checked(sel.parse(), SOURCE, &mut out.problems)
            && let Some(req) =
                crate::next::checked(query.for_label(heading), SOURCE, &mut out.problems)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Section,
                &[SOURCE],
                Request::GetDrug(req),
                fresh,
            ));
        }
        (
            sel.parse().ok().into_iter().collect(),
            format!(
                "No European product information (SmPC) is published yet for {}{status_note}. EMA has published a {}; pass label_section {sel} (--label-section {sel}) to read it.",
                medicine_name(&record.header),
                op.kind.label()
            ),
        )
    } else {
        (
            Box::default(),
            format!(
                "No European product information (SmPC) is published yet for {}{status_note}.",
                medicine_name(&record.header)
            ),
        )
    };
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        parse_hint(&hint),
    );
    status::item(out, true, false, false);
}

fn unreadable_pdf(
    query: &DrugGet,
    header: &DrugHeader,
    doc: &DocumentLink,
    pdf: &PdfText,
    out: &mut Outcome,
) {
    let (reason, why) = match pdf.state {
        PdfTextState::NoText => (
            Reason::Unsupported,
            "the PDF has no embedded text (such as a scan)",
        ),
        PdfTextState::TooLarge => (
            Reason::TooLarge,
            "the PDF exceeds BioMCP's page or size limits",
        ),
        PdfTextState::Garbled => (
            Reason::BadReply,
            "its fonts lack a usable character map and read as gibberish",
        ),
        PdfTextState::Damaged => (Reason::BadReply, "the PDF structure is damaged"),
        PdfTextState::Refused => (
            Reason::DeadlineExceeded,
            "reading exceeded BioMCP's memory or time limit",
        ),
        PdfTextState::Text | PdfTextState::Partial => {
            (Reason::BadReply, "its text could not be read")
        }
    };
    let hint = format!(
        "EMA's published {} ({}) could not be read: {why}.",
        doc.kind.label(),
        doc.url.as_str()
    );
    out.body = label_body(
        query,
        header.clone(),
        Section::unavailable(SOURCE, reason),
        Box::default(),
        parse_hint(&hint),
    );
    status::pdf_item(out, SOURCE, pdf);
}

fn no_smpc_headings(query: &DrugGet, header: &DrugHeader, doc: &DocumentLink, out: &mut Outcome) {
    let hint = format!(
        "EMA's published {} ({}) could not be read: no standard SmPC section headings were found in Annex I.",
        doc.kind.label(),
        doc.url.as_str()
    );
    out.body = label_body(
        query,
        header.clone(),
        Section::unavailable(SOURCE, Reason::BadReply),
        Box::default(),
        parse_hint(&hint),
    );
    status::item(out, true, false, true);
}

fn attach_page_next(query: &DrugGet, fresh: bool, data: &DrugLabelText, out: &mut Outcome) {
    let offset = data.offset;
    let returned = data.fragments.len() as u32;
    let total = data.total.unwrap_or(0);
    out.page = Some(status::page_info(offset, returned, total));
    if let Some(next) = offset
        .checked_add(returned)
        .filter(|n| u64::from(*n) < total)
        && let Some(request) =
            crate::next::checked(query.at_section_offset(next), SOURCE, &mut out.problems)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[SOURCE],
            Request::GetDrug(request),
            fresh,
        ));
    }
}

fn bare_pi_hint(
    record: &ema::MedicineRecord,
    doc: &DocumentLink,
    opinion_selector: Option<&str>,
    opinion_url: Option<&biodata::Text>,
) -> String {
    let mut meta = Vec::new();
    if let Some(date) = doc.stated_date() {
        let shown = date
            .date()
            .map(|d| d.to_string())
            .or_else(|| date.source_text().map(str::to_owned))
            .unwrap_or_default();
        if !shown.is_empty() {
            meta.push(format!("revised {shown}"));
        }
    }
    if let Some(rev) = record.revision_number.as_ref().or(doc.reference.as_ref()) {
        meta.push(format!("revision {}", rev.as_str()));
    }
    meta.push(doc.url.to_string());
    let also = match (opinion_selector, opinion_url) {
        (Some(sel), Some(url)) => format!(" Also published: {sel} ({}).", url.as_str()),
        _ => String::new(),
    };
    format!(
        "EMA European product information ({}). Pass sections as label_section (--label-section on the command line), by number (such as 4.4) or name, separated by commas, to read their text.{also}",
        meta.join(", ")
    )
}

fn non_authorised_hint(record: &ema::MedicineRecord, doc: &DocumentLink) -> Option<String> {
    let status = record.medicine_status.as_ref()?.as_str();
    if status.eq_ignore_ascii_case("Authorised") {
        return None;
    }
    Some(format!(
        "EMA lists {} as {status}; this text is from its published {} ({}).",
        medicine_name(&record.header),
        doc.kind.label(),
        doc.url.as_str()
    ))
}

fn no_room_hint(data: &DrugLabelText) -> Option<String> {
    (data.fragments.is_empty() && data.remaining.is_some()).then(|| {
        "No text: earlier sections in this reply used the label budget; follow next to read this section."
            .to_owned()
    })
}

fn all_headings(parsed: &ParsedProductInfo, opinion: Option<&str>) -> Box<[biodata::Text]> {
    parsed
        .headings()
        .into_iter()
        .chain(opinion.map(str::to_owned))
        .filter_map(|h| h.parse().ok())
        .collect()
}

fn label_body(
    query: &DrugGet,
    identity: DrugHeader,
    label: Section<DrugLabelText>,
    sections: Box<[biodata::Text]>,
    hint: Option<biodata::Text>,
) -> biomcp_types::ReplyData {
    let mut outline = biodata::DrugLabelOutline::default();
    outline.sections = sections;
    (DrugLabel {
        identity,
        hint,
        outline,
        label,
    })
    .with_query(query.clone())
}

fn medicine_name(header: &DrugHeader) -> String {
    let id = header.id.to_string();
    match header.name.as_ref().map(ToString::to_string) {
        Some(name) if name != id => format!("{name} ({id})"),
        _ => id,
    }
}

fn format_status(record: &ema::MedicineRecord) -> String {
    match (
        record.medicine_status.as_ref().map(biodata::Text::as_str),
        record.opinion_status.as_ref().map(biodata::Text::as_str),
    ) {
        (Some(status), Some(op)) => format!(" (status: {status}, {op})"),
        (Some(status), None) => format!(" (status: {status})"),
        (None, Some(op)) => format!(" (opinion: {op})"),
        (None, None) => String::new(),
    }
}

fn parse_hint(text: &str) -> Option<biodata::Text> {
    text.parse().ok()
}

fn used_bytes(part: &Outcome, query: &DrugGet) -> usize {
    if !query.label_find().is_empty() {
        return match &part.body {
            biomcp_types::ReplyData::DrugLabel {
                body: Some(body), ..
            } => serde_json::to_vec(body).map_or(0, |bytes| bytes.len()),
            _ => 0,
        };
    }
    match &part.body {
        biomcp_types::ReplyData::DrugLabel {
            body: Some(body), ..
        } => match &body.label {
            Section::Data { data, .. } => {
                serde_json::to_string(&data.text).map_or(0, |text| text.len().saturating_sub(2))
            }
            _ => 0,
        },
        _ => 0,
    }
}

fn empty(query: &DrugGet) -> Outcome {
    super::empty(DrugLabel::into_reply(query.clone(), None))
}

fn sync_step(out: &mut Outcome) {
    if out.sources.iter().any(crate::next::wants_sync) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[SOURCE],
            Action::Sync {
                bundle: Bundle::EMA,
            },
        ));
    }
}
