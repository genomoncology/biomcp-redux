//! Verify ESearch candidates against ClinVar's structured protein expressions.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/hgvs_types/>

use super::FETCH;
use crate::xml_element::Element;
use biodata::GeneSymbol;
use biomcp_fetch::{Arg, BadReply, Input, Leg, Read, Reply, RequestError, xml::XmlReply};
use biomcp_types::VariantSearch;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Matches = BTreeSet<String>;

pub(super) fn matches(
    leg: &Leg<'_>,
    ids: &[Box<str>],
    query: &VariantSearch,
) -> Result<Matches, RequestError> {
    if ids.is_empty() {
        return Ok(Matches::new());
    }
    let reply = leg.call(
        &FETCH,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("id", Arg::Ids(ids)),
            ("rettype", Arg::Text("vcv")),
            ("is_variationid", Arg::Text("true")),
            ("retmode", Arg::Text("xml")),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Archives>::xml().check(&|archives| {
            if archives.0.len() != ids.len()
                || ids.iter().any(|id| !archives.0.contains_key(id.as_ref()))
            {
                return Err(BadReply);
            }
            Ok(())
        }),
    )?;
    Ok(reply
        .value
        .0
        .into_iter()
        .filter(|(_, allele)| {
            allele.gene.as_ref().is_some_and(|gene| {
                allele
                    .changes
                    .iter()
                    .any(|change| query.matches_synonymous_protein(gene, change))
            })
        })
        .map(|(id, _)| id)
        .collect())
}

#[derive(serde::Deserialize)]
struct Archives(BTreeMap<String, Allele>);

#[derive(Default, serde::Deserialize)]
struct Allele {
    gene: Option<GeneSymbol>,
    changes: Vec<String>,
}

impl Reply for Archives {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

impl XmlReply for Archives {
    fn decode_xml(xml: &str) -> Result<Self, BadReply> {
        let root = Element::root(xml, "ClinVarResult-Set")?;
        if root.child("ERROR")?.is_some() {
            return Err(BadReply);
        }
        let mut records = BTreeMap::new();
        for archive in root.children("VariationArchive")? {
            let id = archive.attr("VariationID")?.ok_or(BadReply)?;
            let allele = archive
                .at(&["ClassifiedRecord", "SimpleAllele"])?
                .or(archive.at(&["IncludedRecord", "SimpleAllele"])?);
            let allele = allele
                .map(protein_expressions)
                .transpose()?
                .unwrap_or_default();
            if records.insert(id, allele).is_some() {
                return Err(BadReply);
            }
        }
        Ok(Self(records))
    }
}

fn protein_expressions(allele: Element<'_>) -> Result<Allele, BadReply> {
    let Some(genes) = allele.child("GeneList")? else {
        return Ok(Allele::default());
    };
    // The expressions are allele-scoped and do not identify a gene individually.
    let genes = genes.children("Gene")?;
    let [gene] = genes.as_slice() else {
        return Ok(Allele::default());
    };
    let gene = gene
        .attr("Symbol")?
        .map(|symbol| symbol.parse())
        .transpose()
        .map_err(|_| BadReply)?;
    let mut changes = Vec::new();
    if let Some(list) = allele.child("HGVSlist")? {
        for hgvs in list.children("HGVS")? {
            if let Some(protein) = hgvs.child("ProteinExpression")?
                && let Some(change) = protein.attr("change")?
            {
                changes.push(change);
            }
        }
    }
    Ok(Allele { gene, changes })
}
