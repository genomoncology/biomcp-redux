//! The shipped drug table, asked for the names that broke its first design and the recorded ones.
use biomcp_adapters::drug_table::{Kind, Reading, Said, lookup, sources};
use std::{collections::BTreeSet, error::Error, io::Read as _};

type Check = Result<(), Box<dyn Error>>;

fn shown(reading: &Reading, forms: bool) -> String {
    let part = |part: &biomcp_adapters::drug_table::Part| {
        let form = part.forms.join("; ");
        let form = (forms && !form.is_empty()).then(|| format!(" [{form}]"));
        format!("{}{}", part.name, form.unwrap_or_default()).to_lowercase()
    };
    let mut parts: Vec<_> = reading.parts.iter().map(part).collect();
    parts.sort();
    let kind = match reading.kind {
        Kind::Drug => "",
        Kind::Group => "group: ",
        Kind::Protein => "protein: ",
    };
    let partial = if reading.partial { "in part: " } else { "" };
    format!("{kind}{partial}{}", parts.join(" + "))
}

#[test]
fn each_name_means_its_drugs() -> Check {
    let mut wrong = Vec::new();
    let table = include_str!("fixtures/drug_table/names.tsv");
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        let (name, expected) = line.split_once('\t').ok_or("a name without an answer")?;
        let readings = lookup(name)?;
        let found: BTreeSet<_> = readings
            .iter()
            .map(|reading| shown(reading, expected.contains('[')))
            .collect();
        let found = found.into_iter().collect::<Vec<_>>().join(" | ");
        if found != expected || readings.iter().any(|reading| reading.said.is_empty()) {
            wrong.push(format!("{name}: {found}, not {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

#[test]
fn a_reading_names_its_source() -> Check {
    let said: Vec<_> = lookup("MMF")?.into_iter().map(|r| r.said).collect();
    assert_eq!(said, [[Said::FdaCommonName], [Said::Ncit]], "MMF");
    let suprep = lookup("Suprep")?;
    let contents = suprep.iter().find(|reading| reading.longer_brand);
    let contents = contents.ok_or("Suprep Bowel Prep Kit answers for Suprep")?;
    assert_eq!(
        shown(contents, false),
        "magnesium sulfate + potassium sulfate + sodium sulfate",
        "all of Suprep"
    );
    Ok(())
}

#[test]
fn a_form_says_who_joined_it_or_kept_it_apart() -> Check {
    let substance = |name: &str| lookup(name).ok()?.first()?.parts.first()?.drug;
    for (name, other, link, why) in [
        (
            "isosorbide mononitrate",
            "ISOSORBIDE",
            "RxNorm form",
            "FDA active part",
        ),
        (
            "gabapentin enacarbil",
            "Gabapentin",
            "RxNorm form",
            "WHO INN",
        ),
    ] {
        let apart = substance(name).and_then(|drug| drug.kept_apart());
        let (linked, said, against) = apart.ok_or("no refusal")?;
        assert_eq!(
            (linked.name(), said, against),
            (other, link, why),
            "{name} is its own drug"
        );
    }
    let imatinib = substance("imatinib").ok_or("no imatinib")?;
    let targets: Vec<_> = imatinib.targets().collect();
    let abl = targets
        .iter()
        .find(|(target, _)| target.uniprot().any(|number| number == "P00519"));
    assert_eq!(abl.map(|(_, action)| *action), Some("inhibitor"), "ABL1");
    let insulin = substance("insulin").ok_or("no insulin")?;
    assert!(
        insulin
            .members()
            .any(|drug| drug.name() == "INSULIN GLARGINE"),
        "insulin glargine is an insulin"
    );
    Ok(())
}

#[test]
fn recorded_names_mean_the_drug_of_their_recorded_answer() -> Check {
    let drugs = |name: &str| -> Result<BTreeSet<_>, Box<dyn Error>> {
        let readings = lookup(name)?;
        let parts = readings.into_iter().flat_map(|reading| reading.parts);
        Ok(parts.map(|part| part.name).collect())
    };
    let (mut checked, mut wrong) = (0, Vec::new());
    for line in include_str!("../../biomcp/tests/runner/drug_names.jsonl").lines() {
        let row: serde_json::Value = serde_json::from_str(line)?;
        let text = |path: &str| row.pointer(path).and_then(serde_json::Value::as_str);
        let (Some("get"), Some("drug"), Some(typed), Some(recorded)) = (
            text("/run/0"),
            text("/run/1"),
            text("/run/2"),
            text("/expect/~1result~1header~1name"),
        ) else {
            continue;
        };
        checked += 1;
        if drugs(typed)?.is_disjoint(&drugs(recorded)?) {
            wrong.push(format!("{typed} isn't {recorded}"));
        }
    }
    assert!(checked > 50, "only {checked} recorded names");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or_default()
}

/// The script writes the names and the program reads them, so both must spell a name alike.
#[test]
fn every_name_in_the_table_is_found() -> Check {
    let file = include_bytes!("../src/drug_table/table.zip");
    assert!(file.len() < 3_000_000, "the table adds over 3 MB");
    let mut text = String::new();
    zip::ZipArchive::new(std::io::Cursor::new(file))?
        .by_index(0)?
        .read_to_string(&mut text)?;
    let sections: Vec<_> = text.split("\n\u{c}\n").collect();
    let [substances, alone, others] = sections[..] else {
        return Err("the table has three sections".into());
    };
    // A cell that points to another line is empty or names one that exists.
    let count = substances.lines().count();
    for line in substances.lines() {
        for (column, cell) in line.split('\t').enumerate() {
            let rows: Vec<_> = match column {
                2 | 4 => vec![cell],
                8 => cell.split('|').map(first_word).collect(),
                9 => cell.split(',').collect(),
                _ => continue,
            };
            for row in rows.into_iter().filter(|_| !cell.is_empty()) {
                assert!(row.parse::<usize>()? < count, "{line}");
            }
        }
    }
    let alone = alone
        .split(['\n', '\t'])
        .flat_map(|cell| cell.split(' ').skip(1));
    let others = others.lines().filter_map(|line| line.split('\t').next());
    let mut missing = Vec::new();
    for name in alone.chain(others) {
        let readings = lookup(name)?;
        let mut parts = readings.iter().flat_map(|reading| &reading.parts);
        if readings.is_empty() || parts.any(|part| part.name.is_empty()) {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    Ok(())
}

#[test]
fn the_table_carries_its_credits() -> Check {
    let credits: Vec<_> = sources().collect();
    for credit in [
        "European Medicines Agency, list of medicines",
        "NCI Thesaurus",
    ] {
        let source = credits.iter().find(|source| source.credit.contains(credit));
        let source = source.ok_or_else(|| format!("no credit for {credit}"))?;
        assert_eq!(source.date.len(), 10, "{credit} is dated");
    }
    Ok(())
}
