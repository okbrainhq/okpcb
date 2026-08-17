//! Gerber layer/function/name mapping (plan §8.2).

/// One manufacturing image layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerSpec {
    /// OKPCB physical layer name (e.g. `F.Cu`).
    pub layer: String,
    /// Archive suffix without the leading dash (e.g. `F_Cu.gtl`).
    pub suffix: String,
    /// Exact `%TF.FileFunction` value.
    pub function: String,
    /// `Positive` or `Negative`.
    pub polarity: &'static str,
    /// Inclusion is always, iff-in-stackup, or iff-nonempty.
    pub inclusion: Inclusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inclusion {
    Always,
    InStackup,
    NonEmpty,
}

/// The ordered manufacturing image layers for a stackup (front-to-back copper
/// first, then mask, paste, silk, profile).
pub fn layer_table(stackup: &[String]) -> Vec<LayerSpec> {
    let n = stackup.len();
    let in_stackup = |layer: &str| stackup.iter().any(|l| l == layer);

    vec![
        LayerSpec {
            layer: "F.Cu".into(),
            suffix: "F_Cu.gtl".into(),
            function: "Copper,L1,Top,Mixed".into(),
            polarity: "Positive",
            inclusion: Inclusion::Always,
        },
        LayerSpec {
            layer: "In1.Cu".into(),
            suffix: "In1_Cu.g1".into(),
            function: "Copper,L2,Inr,Mixed".into(),
            polarity: "Positive",
            inclusion: Inclusion::InStackup,
        },
        LayerSpec {
            layer: "In2.Cu".into(),
            suffix: "In2_Cu.g2".into(),
            function: "Copper,L3,Inr,Mixed".into(),
            polarity: "Positive",
            inclusion: Inclusion::InStackup,
        },
        LayerSpec {
            layer: "B.Cu".into(),
            suffix: "B_Cu.gbl".into(),
            function: format!("Copper,L{n},Bot,Mixed"),
            polarity: "Positive",
            inclusion: Inclusion::Always,
        },
        LayerSpec {
            layer: "F.Mask".into(),
            suffix: "F_Mask.gts".into(),
            function: "Soldermask,Top".into(),
            polarity: "Negative",
            inclusion: Inclusion::Always,
        },
        LayerSpec {
            layer: "B.Mask".into(),
            suffix: "B_Mask.gbs".into(),
            function: "Soldermask,Bot".into(),
            polarity: "Negative",
            inclusion: Inclusion::Always,
        },
        LayerSpec {
            layer: "F.Paste".into(),
            suffix: "F_Paste.gtp".into(),
            function: "Paste,Top".into(),
            polarity: "Positive",
            inclusion: Inclusion::NonEmpty,
        },
        LayerSpec {
            layer: "B.Paste".into(),
            suffix: "B_Paste.gbp".into(),
            function: "Paste,Bot".into(),
            polarity: "Positive",
            inclusion: Inclusion::NonEmpty,
        },
        LayerSpec {
            layer: "F.SilkS".into(),
            suffix: "F_Silkscreen.gto".into(),
            function: "Legend,Top".into(),
            polarity: "Positive",
            inclusion: Inclusion::NonEmpty,
        },
        LayerSpec {
            layer: "B.SilkS".into(),
            suffix: "B_Silkscreen.gbo".into(),
            function: "Legend,Bot".into(),
            polarity: "Positive",
            inclusion: Inclusion::NonEmpty,
        },
        LayerSpec {
            layer: "Edge.Cuts".into(),
            suffix: "Edge_Cuts.gko".into(),
            function: "Profile,NP".into(),
            polarity: "Positive",
            inclusion: Inclusion::Always,
        },
    ]
    .into_iter()
    .filter(|l| match l.inclusion {
        Inclusion::Always => true,
        Inclusion::InStackup => in_stackup(&l.layer),
        Inclusion::NonEmpty => true, // emptiness decided later by the caller
    })
    .collect()
}

/// The archive stem for a project (`<project_id>-r<revision>`).
pub fn stem(project_id: &str, revision: u64) -> String {
    format!("{project_id}-r{revision}")
}

/// Build a full member name from a stem and a layer suffix.
pub fn member_name(stem: &str, suffix: &str) -> String {
    format!("{stem}-{suffix}")
}
