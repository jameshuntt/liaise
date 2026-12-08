//! `LiaiseRegistry::digest` is the registry digest sidecar_evidence already pins in its chunk headers, byte for byte.
//!
//! The reference below is sidecar_evidence's `registry_digest_of`, copied from
//! `kit-sidecar-continuation/daemon/sidecar_evidence/src/codes.rs:226-233` (branch
//! sidecar-production-request-job-wiring, e38cd46aa; the file last changed in 7a9d33c3d), with sha2 as it uses it.
//! `ExecutionCode` is copied from the same file (:15-170) so this build declares the same 19 descriptors, and the four
//! pinned digests are its `REGISTRY_CATALOG` (:248-273).

use liaise::{Liaise, LiaiseCodes, LiaiseDescriptor, LiaiseRegistry};
use sha2::{Digest, Sha256};

/// codes.rs:226-233, unchanged but for the registry id, which the sidecar writes as the literal "sidecar.execution"
/// (the id of its one registry, codes.rs:205).
fn sidecar_registry_digest_of(registry_id: &str, descriptors: &[LiaiseDescriptor]) -> String {
    let mut material = String::from("liaise.registry.v1|") + registry_id;
    for d in descriptors {
        material.push('\n');
        material.push_str(d.digest().as_str());
    }
    format!("sha256:{:x}", Sha256::digest(material))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, LiaiseCodes)]
#[liaise(prefix = "SCEX", domain = "sidecar.execution")]
enum ExecutionCode {
    #[liaise(code = 1, msg = "a Job was accepted for a registered computation", severity = "info", stability = "stable", category = "lifecycle")]
    JobAccepted,
    #[liaise(code = 2, msg = "a leaf executed one bounded slice", severity = "info", stability = "stable", category = "execution")]
    SliceExecuted,
    #[liaise(code = 3, msg = "a leaf capitulated under the balancer's control", severity = "info", stability = "stable", category = "control")]
    LeafCapitulated,
    #[liaise(code = 4, msg = "a leaf's Pin changed phase", severity = "info", stability = "stable", category = "lifecycle")]
    PinTransition,
    #[liaise(code = 5, msg = "a leaf completed", severity = "info", stability = "stable", category = "execution")]
    LeafCompleted,
    #[liaise(code = 6, msg = "an XCCUTE operation was receipted", severity = "info", stability = "stable", category = "external")]
    ExternalOperationReceipted,
    #[liaise(code = 7, msg = "a balancer training row settled", severity = "info", stability = "stable", category = "learning")]
    TrainingRowSettled,
    #[liaise(code = 8, msg = "a Job completed every active leaf", severity = "info", stability = "stable", category = "lifecycle")]
    JobCompleted,
    #[liaise(code = 9, msg = "Fleet realized a computation's target for this node", severity = "info", stability = "stable", category = "realization")]
    TargetRealized,
    #[liaise(code = 10, msg = "an exact artifact was staged and verified", severity = "info", stability = "stable", category = "locality")]
    ArtifactStaged,
    #[liaise(code = 11, msg = "an artifact stage was refused", severity = "info", stability = "stable", category = "locality")]
    StageRefused,
    #[liaise(code = 12, msg = "a staged artifact was evicted", severity = "info", stability = "stable", category = "locality")]
    ArtifactEvicted,
    #[liaise(code = 13, msg = "a leaf executed from a staged artifact", severity = "info", stability = "stable", category = "locality")]
    ArtifactBound,
    #[liaise(code = 14, msg = "a locality recommendation was produced", severity = "info", stability = "stable", category = "locality")]
    LocalityRecommended,
    #[liaise(code = 15, msg = "ingress admitted or refused requests for a computation in one observation interval", severity = "info", stability = "stable", category = "ingress")]
    IngressObserved,
    #[liaise(code = 16, msg = "Fleet observed a node's posture and answer for a service", severity = "info", stability = "stable", category = "fleet")]
    FleetObserved,
    #[liaise(code = 17, msg = "a regional balance controller decided a posture for its cell and settled the interval it governed", severity = "info", stability = "stable", category = "network")]
    RegionDecisionObserved,
    #[liaise(code = 18, msg = "Fleet considered an optimization recommendation and accepted, refused or found it stale", severity = "info", stability = "stable", category = "fleet")]
    FleetRecommendationDecided,
    #[liaise(code = 19, msg = "the evidence storage owner applied, refused or found stale a retention action", severity = "info", stability = "stable", category = "stewardship")]
    StewardshipActionDecided,
}

const ALL: [ExecutionCode; 19] = {
    use ExecutionCode::*;
    [JobAccepted, SliceExecuted, LeafCapitulated, PinTransition, LeafCompleted, ExternalOperationReceipted, TrainingRowSettled, JobCompleted, TargetRealized, ArtifactStaged, StageRefused, ArtifactEvicted, ArtifactBound, LocalityRecommended, IngressObserved, FleetObserved, RegionDecisionObserved, FleetRecommendationDecided, StewardshipActionDecided]
};

/// codes.rs:248-273: (generation, code_count, digest).
const REGISTRY_CATALOG: [(u16, usize, &str); 4] = [
    (1, 8, "sha256:7568653f4ff6ef9f7a64e67591b2d5d63560cd76949b915f6d2cd9cfbd127b4f"),
    (2, 14, "sha256:9310397ed4dba5676acb9c3f12ef7d96994719ee90238959aefbc13434674fee"),
    (3, 16, "sha256:22e109657c2e456af918513bf8350eb6003aa96952287a3ae2a4ad33ddacf5a1"),
    (4, 19, "sha256:4a0ca08de20d416bbdc61c7a8cb517035e177ec842dde4ea99d96c5cfdf903fb"),
];

fn registry(count: usize) -> LiaiseRegistry {
    LiaiseRegistry::new("sidecar.execution", ALL[..count].iter().map(Liaise::descriptor).collect()).unwrap()
}

#[test]
fn every_pinned_sidecar_generation_is_reproduced_by_liaise_registry_digest() {
    for (generation, count, pinned) in REGISTRY_CATALOG {
        let registry = registry(count);
        assert_eq!(format!("sha256:{}", registry.digest()), pinned, "generation {generation}");
        assert_eq!(sidecar_registry_digest_of("sidecar.execution", &registry.descriptors), pinned, "the reference agrees, generation {generation}");
    }
}

#[test]
fn the_material_is_the_sidecars_for_any_registry_and_order_matters() {
    #[derive(Debug, Clone, LiaiseCodes)]
    #[liaise(prefix = "RLY")]
    enum Other {
        #[liaise(code = 3, msg = "the anchor lock is held by {holder}", severity = "warning")]
        LockHeld { holder: &'static str },
        #[liaise(code = 9, msg = "the chain refused the anchor", severity = "fatal")]
        Refused,
    }
    let held = Other::LockHeld { holder: "node-a" }.descriptor();
    let refused = Other::Refused.descriptor();
    for (id, descriptors) in [("relay", vec![held.clone(), refused.clone()]), ("relay", vec![refused.clone(), held.clone()]), ("one", vec![held.clone()]), ("empty", vec![])] {
        let registry = LiaiseRegistry::new(id, descriptors.clone()).unwrap();
        assert_eq!(format!("sha256:{}", registry.digest()), sidecar_registry_digest_of(id, &descriptors), "{id} {}", descriptors.len());
        assert_eq!(registry.digest(), liaise::LiaiseDigest::sha256(registry.stable_material()));
    }
    let forward = LiaiseRegistry::new("relay", vec![held.clone(), refused.clone()]).unwrap().digest();
    let backward = LiaiseRegistry::new("relay", vec![refused, held.clone()]).unwrap().digest();
    let renamed = LiaiseRegistry::new("relay2", vec![held.clone()]).unwrap().digest();
    assert!(forward != backward && renamed != LiaiseRegistry::new("relay", vec![held]).unwrap().digest());
    assert!(registry(19).stable_material().starts_with("liaise.registry.v1|sidecar.execution\n"));
    assert_eq!(registry(19).stable_material().lines().count(), 20);
}
