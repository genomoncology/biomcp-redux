use biodata::{Chromosome, parse_chromosome, without_chr_prefix};

// The public variant selectors use named chromosomes, including the mitochondrial alias.
pub(crate) fn parse_named_chromosome(value: &str) -> Option<Chromosome> {
    let chromosome = parse_chromosome(value).ok()?;
    let name = without_chr_prefix(value);
    if name == chromosome.name() || name == "M" {
        Some(chromosome)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_parser_accepts_primary_names_and_numeric_aliases() {
        for number in 1..=25 {
            let chromosome = Chromosome::new(number).expect("primary chromosome");
            for name in [
                chromosome.name(),
                number.to_string(),
                format!("{number:02}"),
                format!("+{number}"),
            ] {
                assert_eq!(parse_chromosome(&name).ok(), Some(chromosome));
                assert_eq!(
                    parse_chromosome(&format!("chr{name}")).ok(),
                    Some(chromosome)
                );
            }
        }
        for name in ["M", "chrM"] {
            assert_eq!(parse_chromosome(name).ok(), Chromosome::new(25));
        }
    }

    #[test]
    fn public_variant_selectors_accept_named_chromosomes_and_aliases() {
        for number in 1..=25 {
            let chromosome = Chromosome::new(number).expect("primary chromosome");
            let name = chromosome.name();
            assert_eq!(parse_named_chromosome(&name), Some(chromosome));
            assert_eq!(
                parse_named_chromosome(&format!("chr{name}")),
                Some(chromosome)
            );
        }
        for name in ["M", "chrM"] {
            assert_eq!(parse_named_chromosome(name), Chromosome::new(25));
        }
        for name in [
            "", "chr", "chrchr1", "0", "01", "chr23", "24", "25", "26", "mt", "CHR1", " 1",
        ] {
            assert_eq!(parse_named_chromosome(name), None, "{name}");
        }
    }
}
