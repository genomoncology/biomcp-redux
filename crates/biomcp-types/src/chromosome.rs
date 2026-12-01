use biodata::Chromosome;

/// Read primary chromosome names with an optional `chr` prefix and mitochondrial `M` alias.
pub fn parse_chromosome(value: &str) -> Option<Chromosome> {
    let name = value.strip_prefix("chr").unwrap_or(value);
    Chromosome::parse(if name == "M" { "MT" } else { name }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_primary_chromosome_names_and_aliases() {
        for number in 1..=25 {
            let chromosome = Chromosome::new(number).expect("primary chromosome");
            let name = chromosome.name();
            assert_eq!(parse_chromosome(&name), Some(chromosome));
            assert_eq!(parse_chromosome(&format!("chr{name}")), Some(chromosome));
        }
        for name in ["M", "chrM"] {
            assert_eq!(parse_chromosome(name), Chromosome::new(25));
        }
        for name in [
            "", "chr", "chrchr1", "0", "01", "chr23", "24", "25", "26", "mt", "CHR1", " 1",
        ] {
            assert_eq!(parse_chromosome(name), None, "{name}");
        }
    }
}
