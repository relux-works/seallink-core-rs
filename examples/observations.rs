//! Executable SDK contract using synthetic identifiers and no signing material.
use seallink_core::{
    ActorId, BlockHash, Genesis, Mismatch, Network, Position, Query, Registration, Subject,
};

fn main() {
    let query = Query {
        subject: Subject {
            network: Network::NamecoinRegtest,
            genesis: Genesis([1; 32]),
            registration: Registration {
                txid: [2; 32],
                vout: 3,
            },
            actor: ActorId([4; 32]),
        },
        evaluation: Position {
            height: 110,
            hash: BlockHash([5; 32]),
        },
        horizon: Position {
            height: 130,
            hash: BlockHash([6; 32]),
        },
    };
    // Match only the requested view and distinguish missing evidence.
    assert_eq!(query.correlate(Some(&query)), Ok(()));
    assert_eq!(query.correlate(None), Err(Mismatch::Missing));
    // A different chain, outpoint or actor changes the identity being observed.
    let mut r = query;
    r.subject.network = Network::NamecoinMain;
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Chain));
    r = query;
    r.subject.genesis = Genesis([0; 32]);
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Chain));
    r = query;
    r.subject.registration.vout += 1;
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Registration));
    r = query;
    r.subject.actor = ActorId([0; 32]);
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Subject));
    // A replaced block cannot be treated as the same historical observation.
    r = query;
    r.evaluation.hash = BlockHash([0; 32]);
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Observation));
    r = query;
    r.evaluation.height = 131;
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Height));
    r.evaluation.height = 130;
    assert_eq!(query.correlate(Some(&r)), Err(Mismatch::Observation));
    r.evaluation = r.horizon;
    assert_eq!(r.correlate(Some(&r)), Ok(()));
    println!("Observation correlation passed. No ledger verification performed.");
}
