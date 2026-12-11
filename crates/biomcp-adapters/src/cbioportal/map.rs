//! Accepted mutation facts for exact query-layer matching.
use biodata::StudyMutationAllele;
/// A source mutation's genomic allele, after admission and optional-value mapping.
pub(super) fn mutation(row: super::raw::Mutation) -> StudyMutationAllele {
    StudyMutationAllele {
        sample_id: row.sample_id,
        chromosome: row
            .chr
            .as_ref()
            .and_then(|chr| biomcp_types::primary_chromosome(chr.as_str())),
        start_position: row.start_position,
        end_position: row.end_position,
        reference_allele: row.reference_allele,
        variant_allele: row.variant_allele,
        ncbi_build: row.ncbi_build,
    }
}
