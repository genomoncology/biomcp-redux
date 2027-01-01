//! Which studies commercial use may see, by the study descriptions that have been read.
/// Reviewed reason for withholding a study from commercial-only study reads.
/// Refresh this checked-in list when reviewing a changed public study catalog.
pub fn commercial_restriction(id: &str) -> Option<&'static str> {
    include_str!("commercial-restrictions.tsv")
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            Some((fields.next()?, fields.next()?))
        })
        .find_map(|(study, reason)| (study == id).then_some(reason))
}
/// Whether the study's description has been read. `scripts/cbioportal_studies.py` writes the list.
pub fn commercial_read(id: &str) -> bool {
    include_str!("commercial-read.txt")
        .lines()
        .any(|study| study == id)
}
