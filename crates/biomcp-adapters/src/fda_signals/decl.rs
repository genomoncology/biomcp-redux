//! FDA website identity and pacing shared by the quarterly index and reports.
use crate::decl::{Guidance, Probe, SourceDecl};
use biomcp_fetch::{KeyUse, Quota, Rate, SourceKey, SourceSpec};
use biomcp_types::Source;
use std::time::Duration;

/// The command and source selector for FDA safety signals.
pub const NAME: &str = "fda-safety-signals";
pub(super) static ARCHIVE_QUOTA: Quota = Quota::new(
    SourceKey::declare("fda-safety-signal-archive"),
    Rate::per_second(1),
    None,
    1,
);

pub(super) const INDEX: &str = concat!(
    "/drugs/fda-adverse-event-monitoring-system-aems/",
    "new-safety-information-or-potential-signals-serious-risks-identified-fda-adverse-event-monitoring"
);

/// FDA website policy: “They are in the public domain and may be republished, reprinted and otherwise used freely”.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: crate::fda_dsc::SPEC.user_agent,
    source: Source::FdaSafetySignals,
    base: crate::fda_dsc::SITE,
    terms: crate::fda_dsc::SPEC.terms,
    quota: &crate::quotas::FDA_DSC,
    key: KeyUse::None,
    deadline: Duration::from_secs(8),
    command_budget: None,
};

pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &crate::fda_signals::decl::SPEC,
    display: "FDA Potential Safety Signals",
    discovery_aliases: &["FDA quarterly safety signals"],
    registry_order: Some(67),
    probe: Probe::Get(INDEX, &[]),
    components: &[],
    auxiliary: &[],
    bundles: &[&BUNDLE],
    guidance: Guidance {
        deadline: None,
        quota: Some(
            "FDA web lists share a 30-second request interval as requested in FDA's robots.txt.",
        ),
    },
    key: None,
};

pub(crate) static BUNDLE: crate::decl::BundleDecl = crate::decl::BundleDecl {
    name: NAME,
    help: "Read and cache FDA's listed safety-signal quarters, including the archive.",
    source: super::SOURCE,
    order: 20,
    sync: super::sync::sync,
    state: super::sync::state,
};
