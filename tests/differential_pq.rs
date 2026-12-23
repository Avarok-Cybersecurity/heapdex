//! Random operation sequences run against heapdex and against priority-queue 2.7.0 (a
//! black-box oracle). Priorities carry the item, so no two elements tie and every result,
//! including the iteration order and the serialized form, must agree exactly.

use heapdex::PriorityQueue;
use priority_queue::PriorityQueue as Oracle;
use proptest::prelude::*;

type Prio = (u8, u16);

#[derive(Debug, Clone)]
enum Op {
    Push(u16, u8),
    PushIncrease(u16, u8),
    PushDecrease(u16, u8),
    Change(u16, u8),
    ChangeBy(u16, u8),
    Remove(u16),
    Pop,
    PopIf(u8),
    Retain(u8),
    ExtractSome(u8, u8),
    IterMutAdd(u8),
    Extend(Vec<(u16, u8)>),
    Append(Vec<(u16, u8)>),
}

fn op() -> impl Strategy<Value = Op> {
    let key = 0u16..40;
    prop_oneof![
        6 => (key.clone(), any::<u8>()).prop_map(|(k, p)| Op::Push(k, p)),
        1 => (key.clone(), any::<u8>()).prop_map(|(k, p)| Op::PushIncrease(k, p)),
        1 => (key.clone(), any::<u8>()).prop_map(|(k, p)| Op::PushDecrease(k, p)),
        2 => (key.clone(), any::<u8>()).prop_map(|(k, p)| Op::Change(k, p)),
        1 => (key.clone(), any::<u8>()).prop_map(|(k, p)| Op::ChangeBy(k, p)),
        2 => key.clone().prop_map(Op::Remove),
        3 => Just(Op::Pop),
        1 => any::<u8>().prop_map(Op::PopIf),
        1 => (2u8..6).prop_map(Op::Retain),
        1 => ((2u8..6), (0u8..4)).prop_map(|(m, t)| Op::ExtractSome(m, t)),
        1 => any::<u8>().prop_map(Op::IterMutAdd),
        1 => proptest::collection::vec((key.clone(), any::<u8>()), 0..12).prop_map(Op::Extend),
        1 => proptest::collection::vec((key, any::<u8>()), 0..12).prop_map(Op::Append),
    ]
}

fn pr(key: u16, p: u8) -> Prio {
    (p, key)
}

fn apply(ours: &mut PriorityQueue<u16, Prio>, oracle: &mut Oracle<u16, Prio>, op: &Op) {
    match op.clone() {
        Op::Push(k, p) => assert_eq!(ours.push(k, pr(k, p)), oracle.push(k, pr(k, p))),
        Op::PushIncrease(k, p) => assert_eq!(
            ours.push_increase(k, pr(k, p)),
            oracle.push_increase(k, pr(k, p))
        ),
        Op::PushDecrease(k, p) => assert_eq!(
            ours.push_decrease(k, pr(k, p)),
            oracle.push_decrease(k, pr(k, p))
        ),
        Op::Change(k, p) => assert_eq!(
            ours.change_priority(&k, pr(k, p)),
            oracle.change_priority(&k, pr(k, p))
        ),
        Op::ChangeBy(k, p) => {
            let set = |q: &mut Prio| q.0 = q.0.wrapping_add(p);
            assert_eq!(
                ours.change_priority_by(&k, set),
                oracle.change_priority_by(&k, set)
            );
        }
        Op::Remove(k) => assert_eq!(ours.remove(&k), oracle.remove(&k)),
        Op::Pop => assert_eq!(ours.pop(), oracle.pop()),
        Op::PopIf(t) => {
            let pred = |_: &mut u16, q: &mut Prio| {
                q.0 = q.0.wrapping_sub(t % 3);
                q.0 % 2 == 0
            };
            assert_eq!(ours.pop_if(pred), oracle.pop_if(pred));
        }
        Op::Retain(m) => {
            ours.retain(|k, _| k % u16::from(m) != 0);
            oracle.retain(|k, _| k % u16::from(m) != 0);
        }
        Op::ExtractSome(m, take) => {
            let pred = |k: &mut u16, q: &mut Prio| {
                q.0 = q.0.wrapping_add(1);
                *k % u16::from(m) == 0
            };
            let a: Vec<_> = ours.extract_if(pred).take(usize::from(take)).collect();
            let b: Vec<_> = oracle.extract_if(pred).take(usize::from(take)).collect();
            assert_eq!(a, b);
        }
        Op::IterMutAdd(d) => {
            ours.iter_mut().for_each(|(_, q)| q.0 = q.0.wrapping_add(d));
            oracle
                .iter_mut()
                .for_each(|(_, q)| q.0 = q.0.wrapping_add(d));
        }
        Op::Extend(pairs) => {
            ours.extend(pairs.iter().map(|&(k, p)| (k, pr(k, p))));
            oracle.extend(pairs.iter().map(|&(k, p)| (k, pr(k, p))));
        }
        Op::Append(pairs) => {
            let mut a: PriorityQueue<u16, Prio> =
                pairs.iter().map(|&(k, p)| (k, pr(k, p))).collect();
            let mut b: Oracle<u16, Prio> = pairs.iter().map(|&(k, p)| (k, pr(k, p))).collect();
            ours.append(&mut a);
            oracle.append(&mut b);
            assert_eq!(a.len(), b.len());
        }
    }
}

fn same_state(ours: &PriorityQueue<u16, Prio>, oracle: &Oracle<u16, Prio>) {
    assert_eq!(ours.len(), oracle.len());
    assert_eq!(ours.peek(), oracle.peek());
    let a: Vec<_> = ours.iter().map(|(k, p)| (*k, *p)).collect();
    let b: Vec<_> = oracle.iter().map(|(k, p)| (*k, *p)).collect();
    assert_eq!(a, b);
    for (k, p) in &a {
        assert_eq!(ours.get_priority(k), Some(p));
        assert!(ours.contains(k));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn behaves_like_priority_queue_2_7(ops in proptest::collection::vec(op(), 0..120)) {
        let mut ours = PriorityQueue::new();
        let mut oracle = Oracle::new();
        for op in &ops {
            apply(&mut ours, &mut oracle, op);
            same_state(&ours, &oracle);
        }
        prop_assert_eq!(serde_json::to_string(&ours).unwrap(), serde_json::to_string(&oracle).unwrap());
        prop_assert_eq!(ours.clone().into_vec(), oracle.clone().into_vec());
        prop_assert_eq!(ours.clone().into_sorted_vec(), oracle.clone().into_sorted_vec());
        let ours_sorted: Vec<_> = ours.into_sorted_iter().collect();
        let oracle_sorted: Vec<_> = oracle.into_sorted_iter().collect();
        prop_assert_eq!(ours_sorted, oracle_sorted);
    }
}
