use super::detail_raw as raw;
use biodata::{
    FaersDrug, FaersIdentifiers, FaersPatient, FaersReaction, FaersReport, FaersReporter,
    FaersSeriousness, ReportDate,
};
type Patient = (
    Option<FaersPatient>,
    Box<[FaersDrug]>,
    Box<[FaersReaction]>,
    super::Positions,
    super::Extras,
);
pub(super) fn report(mut r: raw::Report) -> crate::Mapped<super::positions::Report> {
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Faers,
        record: crate::mapped::record(&r.safetyreportid),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let seriousness = seriousness(&mut r, &mut problems);
    let raw_patient = problems.field("patient", r.patient);
    let (patient, drugs, reactions, positions, extras) = match raw_patient {
        Some(p) => patient(p, &mut problems, &mut refusals),
        None => (
            None,
            Box::default(),
            Box::default(),
            super::Positions::default(),
            super::Extras::default(),
        ),
    };
    let received_format = problems.field("receivedateformat", r.receivedateformat);
    let latest_received_format = problems.field("receiptdateformat", r.receiptdateformat);
    let transmitted_format = problems.field("transmissiondateformat", r.transmissiondateformat);
    let value = FaersReport {
        report_id: r.safetyreportid,
        report_version: problems.field("safetyreportversion", r.safetyreportversion),
        received: dated(
            problems.field("receivedate", r.receivedate),
            received_format.as_deref(),
        ),
        received_format,
        latest_received: dated(
            problems.field("receiptdate", r.receiptdate),
            latest_received_format.as_deref(),
        ),
        latest_received_format,
        transmitted: dated(
            problems.field("transmissiondate", r.transmissiondate),
            transmitted_format.as_deref(),
        ),
        transmitted_format,
        serious: problems.field("serious", r.serious),
        seriousness,
        patient,
        reporter: problems
            .field("primarysource", r.primarysource)
            .map(|s| FaersReporter {
                qualification: problems.field("qualification", s.qualification),
                country: problems.field("reportercountry", s.reportercountry),
            }),
        drugs,
        reactions,
    };
    crate::Mapped {
        refusals,
        value: super::positions::Report {
            data: value,
            positions,
            extras,
        },
        problems: problems.list,
    }
}
fn seriousness(
    r: &mut raw::Report,
    problems: &mut crate::mapped::Problems,
) -> Option<FaersSeriousness> {
    let seriousness = FaersSeriousness {
        death: problems
            .field("seriousnessdeath", r.seriousnessdeath.take())
            .map(Into::into),
        life_threatening: problems
            .field(
                "seriousnesslifethreatening",
                r.seriousnesslifethreatening.take(),
            )
            .map(Into::into),
        hospitalization: problems
            .field(
                "seriousnesshospitalization",
                r.seriousnesshospitalization.take(),
            )
            .map(Into::into),
        disability: problems
            .field("seriousnessdisabling", r.seriousnessdisabling.take())
            .map(Into::into),
        congenital_anomaly: problems
            .field(
                "seriousnesscongenitalanomali",
                r.seriousnesscongenitalanomali.take(),
            )
            .map(Into::into),
        other: problems
            .field("seriousnessother", r.seriousnessother.take())
            .map(Into::into),
    };
    let has_flags = seriousness.death.is_some()
        || seriousness.life_threatening.is_some()
        || seriousness.hospitalization.is_some()
        || seriousness.disability.is_some()
        || seriousness.congenital_anomaly.is_some()
        || seriousness.other.is_some();
    has_flags.then_some(seriousness)
}

fn patient(
    p: raw::Patient,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Patient {
    let age_unit = p
        .patientonsetageunit
        .as_ref()
        .and_then(crate::raw::Field::as_ref)
        .cloned();
    let case_event_date = problems.field("patient.summary", p.summary).and_then(|s| {
        problems.field(
            "patient.summary.narrativeincludeclinical",
            s.narrativeincludeclinical,
        )
    });
    let patient = Some(FaersPatient {
        age: age(problems, p.patientonsetage, p.patientonsetageunit),
        sex: problems.field("patient.patientsex", p.patientsex),
        weight: problems.field("patient.patientweight", p.patientweight),
    });
    let (drugs, drug_positions) = problems.indexed_fields("patient.drug", p.drug, refusals);
    let drugs = drugs
        .into_vec()
        .into_iter()
        .map(|v| drug(v, problems))
        .collect();
    let (reactions, reaction_positions) =
        problems.indexed_fields("patient.reaction", p.reaction, refusals);
    let reactions = reactions
        .into_vec()
        .into_iter()
        .map(|v| FaersReaction {
            term: problems
                .source_field("patient.reaction.reactionmeddrapt", v.reactionmeddrapt)
                .map(|label| biodata::Concept { id: None, label }),
            vocabulary_version: problems.field(
                "patient.reaction.reactionmeddraversionpt",
                v.reactionmeddraversionpt,
            ),
            outcome: problems.field("patient.reaction.reactionoutcome", v.reactionoutcome),
        })
        .collect();
    (
        patient,
        drugs,
        reactions,
        super::Positions {
            drugs: drug_positions,
            reactions: reaction_positions,
        },
        super::Extras {
            case_event_date,
            age_unit,
        },
    )
}
fn identifiers(r: raw::Identifiers, p: &mut crate::mapped::Problems) -> FaersIdentifiers {
    FaersIdentifiers {
        unii: p.optional_fields("unii", r.unii).map(Vec::into_boxed_slice),
        rxcui: p
            .optional_fields("rxcui", r.rxcui)
            .map(Vec::into_boxed_slice),
        product_ndc: p
            .optional_fields("product_ndc", r.product_ndc)
            .map(Vec::into_boxed_slice),
        package_ndc: p
            .optional_fields("package_ndc", r.package_ndc)
            .map(Vec::into_boxed_slice),
        spl_id: p
            .optional_fields("spl_id", r.spl_id)
            .map(Vec::into_boxed_slice),
        spl_set_id: p
            .optional_fields("spl_set_id", r.spl_set_id)
            .map(Vec::into_boxed_slice),
        application_number: p
            .optional_fields("application_number", r.application_number)
            .map(Vec::into_boxed_slice),
    }
}
fn drug(r: raw::Drug, p: &mut crate::mapped::Problems) -> FaersDrug {
    let start_date_format = p.field("drugstartdateformat", r.drugstartdateformat);
    let end_date_format = p.field("drugenddateformat", r.drugenddateformat);
    FaersDrug {
        product_name: p.field("medicinalproduct", r.medicinalproduct),
        role: p.field("drugcharacterization", r.drugcharacterization),
        indication: p.field("drugindication", r.drugindication),
        administration_route: p.field("drugadministrationroute", r.drugadministrationroute),
        authorization_number: p.field("drugauthorizationnumb", r.drugauthorizationnumb),
        batch_number: p.field("drugbatchnumb", r.drugbatchnumb),
        cumulative_dose: p.field("drugcumulativedosagenumb", r.drugcumulativedosagenumb),
        cumulative_dose_unit: p.field("drugcumulativedosageunit", r.drugcumulativedosageunit),
        dose_form: p.field("drugdosageform", r.drugdosageform),
        dosage_text: p.field("drugdosagetext", r.drugdosagetext),
        end_date: dated(
            p.field("drugenddate", r.drugenddate),
            end_date_format.as_deref(),
        ),
        end_date_format,
        dose_interval_definition: p.field(
            "drugintervaldosagedefinition",
            r.drugintervaldosagedefinition,
        ),
        dose_interval_unit_number: p
            .field("drugintervaldosageunitnumb", r.drugintervaldosageunitnumb),
        readministration_result: p.field("drugrecurreadministration", r.drugrecurreadministration),
        separate_dose_count: p.field("drugseparatedosagenumb", r.drugseparatedosagenumb),
        start_date: dated(
            p.field("drugstartdate", r.drugstartdate),
            start_date_format.as_deref(),
        ),
        start_date_format,
        structured_dose: p.field("drugstructuredosagenumb", r.drugstructuredosagenumb),
        structured_dose_unit: p.field("drugstructuredosageunit", r.drugstructuredosageunit),
        treatment_duration: p.field("drugtreatmentduration", r.drugtreatmentduration),
        treatment_duration_unit: p.field("drugtreatmentdurationunit", r.drugtreatmentdurationunit),
        action_taken: p.field("actiondrug", r.actiondrug),
        additional_information: p.field("drugadditional", r.drugadditional),
        identifiers: p
            .field("patient.drug.openfda", r.openfda)
            .map(|v| identifiers(v, p)),
    }
}

fn age(
    p: &mut crate::mapped::Problems,
    value: Option<crate::raw::Field<String>>,
    unit: Option<crate::raw::Field<Box<str>>>,
) -> Option<biodata::WithUnit<biodata::FiniteNumber, biodata::FaersAgeUnit>> {
    let supplied = unit.is_some();
    let unit = p
        .field("patient.patientonsetageunit", unit)
        .and_then(|code| {
            p.optional(
                "patient.patientonsetageunit",
                Some(code.parse::<biodata::FaersAgeUnit>()),
            )
        });
    let raw = p.field("patient.patientonsetage", value)?;
    let value = p.optional(
        "patient.patientonsetage",
        Some(
            raw.parse::<f64>()
                .map_err(|_| ())
                .and_then(|n| biodata::FiniteNumber::try_from(n).map_err(|_| ())),
        ),
    )?;
    if supplied && unit.is_none() {
        return None;
    }
    Some(biodata::WithUnit { value, unit })
}

// E2B date format codes used in openFDA, including the month precision seen in drug rows.
fn dated(text: Option<Box<str>>, format: Option<&str>) -> Option<ReportDate> {
    let text = text?;
    let width = match format {
        Some("102") => 8,
        Some("610") => 6,
        Some("602") => 4,
        _ => return Some(ReportDate::SourceText(text)),
    };
    Some(crate::adverse_event_sources::report_date(text, width))
}
