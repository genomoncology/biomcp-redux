//! Source facts shared by discovery, health and commands.
use crate::decl::{Guidance, Probe, SourceDecl};
use biomcp_fetch::Arg;
pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &super::SPEC,
    display: "NCI Thesaurus",
    discovery_aliases: &["NCIt", "NCI EVS"],
    registry_order: Some(62),
    probe: Probe::Get(
        "/ncit",
        &[
            ("list", Arg::Text("C3224")), // C3224 (melanoma)
            ("include", Arg::Text("minimal")),
        ],
    ),
    components: &[],
    auxiliary: &[],
    bundles: &[],
    guidance: Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};
