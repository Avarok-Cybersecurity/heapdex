//! Random operation sequences run against heapdex's DoublePriorityQueue and against
//! priority-queue 2.7.0's (a black-box oracle). Priorities carry the item, so no two elements
//! tie. `iter_mut` is driven forwards only: the oracle's `next_back` and `len` have known
//! defects (#80, #81).

use heapdex::DoublePriorityQueue;
use priority_queue::DoublePriorityQueue as Oracle;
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
    PopMin,
    PopMax,
    PopMinIf(u8),
    PopMaxIf(u8),
    Extend(Vec<(u16, u8)>),
    Append(Vec<(u16, u8)>),
    Retain(u8),
    ExtractSome(u8, u8),
    IterMutAdd(u8),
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
        2 => Just(Op::PopMin),
        2 => Just(Op::PopMax),
        1 => any::<u8>().prop_map(Op::PopMinIf),
        1 => any::<u8>().prop_map(Op::PopMaxIf),
        1 => proptest::collection::vec((key.clone(), any::<u8>()), 0..12).prop_map(Op::Extend),
        1 => proptest::collection::vec((key, any::<u8>()), 0..12).prop_map(Op::Append),
        1 => (2u8..6).prop_map(Op::Retain),
        1 => ((2u8..6), (0u8..4)).prop_map(|(m, t)| Op::ExtractSome(m, t)),
        1 => any::<u8>().prop_map(Op::IterMutAdd),
    ]
}

fn pr(key: u16, p: u8) -> Prio {
    (p, key)
}

fn apply(ours: &mut DoublePriorityQueue<u16, Prio>, oracle: &mut Oracle<u16, Prio>, op: &Op) {
    let pred = |t: u8| {
        move |_: &mut u16, q: &mut Prio| {
            q.0 = q.0.wrapping_add(t % 5);
            q.0 % 2 == 0
        }
    };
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
            let set = |q: &mut Prio| q.0 = q.0.wrapping_sub(p);
            assert_eq!(
                ours.change_priority_by(&k, set),
                oracle.change_priority_by(&k, set)
            );
        }
        Op::Remove(k) => assert_eq!(ours.remove(&k), oracle.remove(&k)),
        Op::PopMin => assert_eq!(ours.pop_min(), oracle.pop_min()),
        Op::PopMax => assert_eq!(ours.pop_max(), oracle.pop_max()),
        Op::PopMinIf(t) => assert_eq!(ours.pop_min_if(pred(t)), oracle.pop_min_if(pred(t))),
        Op::PopMaxIf(t) => assert_eq!(ours.pop_max_if(pred(t)), oracle.pop_max_if(pred(t))),
        Op::Extend(pairs) => {
            ours.extend(pairs.iter().map(|&(k, p)| (k, pr(k, p))));
            oracle.extend(pairs.iter().map(|&(k, p)| (k, pr(k, p))));
        }
        Op::Append(pairs) => {
            let mut a: DoublePriorityQueue<u16, Prio> =
                pairs.iter().map(|&(k, p)| (k, pr(k, p))).collect();
            let mut b: Oracle<u16, Prio> = pairs.iter().map(|&(k, p)| (k, pr(k, p))).collect();
            ours.append(&mut a);
            oracle.append(&mut b);
            assert_eq!(a.len(), b.len());
        }
        Op::Retain(m) => {
            ours.retain_mut(|k, q| {
                q.0 = q.0.wrapping_add(3);
                *k % u16::from(m) != 0
            });
            oracle.retain_mut(|k, q| {
                q.0 = q.0.wrapping_add(3);
                *k % u16::from(m) != 0
            });
        }
        Op::ExtractSome(m, take) => {
            let pred = |k: &mut u16, q: &mut Prio| {
                q.0 = q.0.wrapping_sub(1);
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
    }
}

fn same_state(ours: &DoublePriorityQueue<u16, Prio>, oracle: &Oracle<u16, Prio>) {
    assert_eq!(ours.len(), oracle.len());
    assert_eq!(ours.peek_min(), oracle.peek_min());
    assert_eq!(ours.peek_max(), oracle.peek_max());
    let a: Vec<_> = ours.iter().map(|(k, p)| (*k, *p)).collect();
    let b: Vec<_> = oracle.iter().map(|(k, p)| (*k, *p)).collect();
    assert_eq!(a, b);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn behaves_like_priority_queue_2_7(ops in proptest::collection::vec(op(), 0..120)) {
        let mut ours = DoublePriorityQueue::new();
        let mut oracle = Oracle::new();
        for op in &ops {
            apply(&mut ours, &mut oracle, op);
            same_state(&ours, &oracle);
        }
        prop_assert_eq!(serde_json::to_string(&ours).unwrap(), serde_json::to_string(&oracle).unwrap());
        prop_assert_eq!(ours.clone().into_ascending_sorted_vec(), oracle.clone().into_ascending_sorted_vec());
        prop_assert_eq!(ours.clone().into_descending_sorted_vec(), oracle.clone().into_descending_sorted_vec());
        let mut a = ours.into_sorted_iter();
        let mut b = oracle.into_sorted_iter();
        loop {
            let (x, y) = (a.next_back(), b.next_back());
            prop_assert_eq!(&x, &y);
            let (x, y) = (a.next(), b.next());
            prop_assert_eq!(&x, &y);
            if x.is_none() {
                break;
            }
        }
    }
}
