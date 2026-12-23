use super::*;
use alloc::vec::Vec;
use proptest::prelude::*;

fn check_positions<P>(heap: &Heap<P>) {
    assert_eq!(heap.nodes.len(), heap.pos.len());
    for (slot, &index) in heap.pos.iter().enumerate() {
        assert_eq!(
            heap.nodes[index].slot, slot,
            "pos and slots are inverse permutations"
        );
    }
}

fn check_max4(heap: &Heap<i32>) {
    check_positions(heap);
    for index in 1..heap.len() {
        assert!(
            heap.priority(index) <= heap.priority((index - 1) / 4),
            "max-heap order at {index}"
        );
    }
}

fn check_minmax(heap: &Heap<i32>) {
    check_positions(heap);
    for index in 1..heap.len() {
        let mut ancestor = index;
        while ancestor > 0 {
            ancestor = (ancestor - 1) / 2;
            let (value, above) = (heap.priority(index), heap.priority(ancestor));
            if minmax_on_min_level(ancestor) {
                assert!(above <= value, "min ancestor {ancestor} above {index}");
            } else {
                assert!(above >= value, "max ancestor {ancestor} above {index}");
            }
        }
    }
}

fn minmax_on_min_level(index: usize) -> bool {
    (usize::BITS - 1 - (index + 1).leading_zeros()) % 2 == 0
}

#[derive(Debug, Clone)]
enum Op {
    Push(i32),
    Change(usize, i32),
    Remove(usize),
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    proptest::collection::vec(
        prop_oneof![
            (-50i32..50).prop_map(Op::Push),
            (any::<usize>(), -50i32..50).prop_map(|(i, p)| Op::Change(i, p)),
            any::<usize>().prop_map(Op::Remove),
        ],
        0..200,
    )
}

fn run<D: Discipline>(ops: &[Op], check: fn(&Heap<i32>)) {
    let mut heap = Heap::new();
    let mut model: Vec<i32> = Vec::new();
    for op in ops {
        match *op {
            Op::Push(p) => {
                let index = heap.push(p);
                D::fix(&mut heap, index);
                model.push(p);
            }
            Op::Change(i, p) if !model.is_empty() => {
                let index = i % heap.len();
                let slot = heap.nodes[index].slot;
                heap.nodes[index].priority = p;
                model[slot] = p;
                D::fix(&mut heap, index);
            }
            Op::Remove(i) if !model.is_empty() => {
                let index = i % heap.len();
                let (p, freed, refix) = heap.remove(index);
                assert_eq!(model.swap_remove(freed), p);
                if refix {
                    D::fix(&mut heap, index);
                }
            }
            _ => {}
        }
        check(&heap);
        for (slot, &p) in model.iter().enumerate() {
            assert_eq!(*heap.priority_of_slot(slot), p);
        }
    }
    heap.align();
    check_positions(&heap);
    D::build(&mut heap);
    check(&heap);
}

proptest! {
    #[test]
    fn max4_keeps_order_and_positions(ops in ops()) {
        run::<Max4>(&ops, check_max4);
    }

    #[test]
    fn minmax_keeps_order_and_positions(ops in ops()) {
        run::<MinMax>(&ops, check_minmax);
    }

    #[test]
    fn minmax_max_index_is_the_maximum(values in proptest::collection::vec(-20i32..20, 1..60)) {
        let mut heap = Heap::new();
        for v in &values {
            let index = heap.push(*v);
            MinMax::fix(&mut heap, index);
        }
        let at = MinMax::max_index(&heap).unwrap();
        prop_assert_eq!(heap.priority(at), values.iter().max().unwrap());
        prop_assert_eq!(heap.priority(0), values.iter().min().unwrap());
    }
}
