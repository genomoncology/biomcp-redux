//! An alternative sequence is admitted only under its exact native FASTA identity.
use super::{SPEC, Scope};
use biodata::{AminoAcids, ProteinAudit, ProteinSequence, UniProtIsoform};
use biomcp_fetch::{Freshness, Leg, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::Reason;
/// Retrieve a direct alternative sequence; never construct it from displayed coordinates.
pub fn sequence(leg: &Leg<'_>, id: &UniProtIsoform) -> Result<ProteinSequence, RequestError> {
    scoped_sequence(leg, id)?.map_err(|_| sequence_error(Reason::OutOfScope))
}

/// Retrieve an exact alternative sequence or the scope stated by its FASTA header.
pub fn scoped_sequence(
    leg: &Leg<'_>,
    id: &UniProtIsoform,
) -> Result<Result<ProteinSequence, Scope>, RequestError> {
    let ep = SPEC
        .get("")
        .with_path(format!("/uniprotkb/{id}.fasta"))?
        .bytes(1024 * 1024)
        .identity_encoding()
        .stall_retry(super::STALL_LIMIT)
        .fresh(Freshness::Days(7));
    let bytes = leg
        .call(
            &ep,
            Input::Params(&[]),
            Read::bytes()
                .validate_body(&|bytes| parse(bytes, id).map(|_| ()))
                .cache_if(&|bytes| matches!(header(&bytes.0, id), Ok((None, _)))),
        )
        .map(|received| received.value.0)?;
    parse(&bytes, id).map_err(sequence_error)
}

fn sequence_error(reason: Reason) -> RequestError {
    RequestError::Source(biomcp_fetch::SourceError {
        source: biomcp_types::Source::UniProt,
        reason,
        status: None,
        tls_cause: None,
        retry_after: None,
    })
}

fn header<'a>(
    bytes: &'a [u8],
    id: &UniProtIsoform,
) -> Result<(Option<Scope>, std::str::Lines<'a>), Reason> {
    let text = std::str::from_utf8(bytes).map_err(|_| Reason::BadReply)?;
    let mut lines = text.lines();
    let header = lines.next().ok_or(Reason::BadReply)?;
    let mut fields = header.splitn(3, '|');
    let database = fields.next().ok_or(Reason::BadReply)?;
    let taxonomy = fields
        .next()
        .filter(|accession| *accession == id.as_str())
        .and_then(|_| fields.next())
        .and_then(|details| {
            details
                .split_whitespace()
                .find_map(|field| field.strip_prefix("OX="))
        })
        .ok_or(Reason::BadReply)?;
    let taxon = taxonomy.parse::<u32>().map_err(|_| Reason::BadReply)?;
    if taxon == 0 {
        return Err(Reason::BadReply);
    }
    let scope = match database {
        ">sp" | ">tr" if taxon != super::HUMAN => Some(Scope::NonHuman),
        ">tr" => Some(Scope::Unreviewed),
        ">sp" => None,
        _ => return Err(Reason::BadReply),
    };
    Ok((scope, lines))
}

fn parse(bytes: &[u8], id: &UniProtIsoform) -> Result<Result<ProteinSequence, Scope>, Reason> {
    let (scope, lines) = header(bytes, id)?;
    if let Some(scope) = scope {
        return Ok(Err(scope));
    }
    let sequence = lines.collect::<String>();
    let sequence = AminoAcids::new(&sequence).map_err(|_| Reason::BadReply)?;
    let length = u32::try_from(sequence.as_str().len()).map_err(|_| Reason::BadReply)?;
    Ok(Ok(ProteinSequence {
        accession: id.clone(),
        sequence,
        length,
        crc64: None,
        md5: None,
        audit: ProteinAudit {
            entry_version: None,
            sequence_version: None,
            first_public: None,
            last_annotation_update: None,
            last_sequence_update: None,
            release: None,
        },
    }))
}
