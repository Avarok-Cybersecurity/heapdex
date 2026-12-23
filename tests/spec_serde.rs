//! serde wire form and error texts (docs/spec/03-pq-traits.md, rows E120–E135).
#![cfg(feature = "serde")]

use heapdex::{DoublePriorityQueue, PriorityQueue};
use serde_test::{assert_tokens, Token};

type Pq = PriorityQueue<&'static str, i32>;

#[test]
fn e124_e125_token_stream() {
    let q: Pq = [("a", 3), ("b", 1)].into_iter().collect();
    let tokens = [
        Token::Seq { len: Some(2) },
        Token::Tuple { len: 2 },
        Token::BorrowedStr("a"),
        Token::I32(3),
        Token::TupleEnd,
        Token::Tuple { len: 2 },
        Token::BorrowedStr("b"),
        Token::I32(1),
        Token::TupleEnd,
        Token::SeqEnd,
    ];
    assert_tokens(&q, &tokens);
    let d: DoublePriorityQueue<&str, i32> = [("a", 3), ("b", 1)].into_iter().collect();
    assert_tokens(&d, &tokens);
    assert_tokens(&Pq::new(), &[Token::Seq { len: Some(0) }, Token::SeqEnd]);
}

#[test]
fn e120_e128_json() {
    let mut q: PriorityQueue<String, i32> = [("a", 3), ("b", 1), ("c", 2)]
        .map(|(i, p)| (i.to_string(), p))
        .into_iter()
        .collect();
    assert_eq!(
        serde_json::to_string(&q).unwrap(),
        r#"[["a",3],["b",1],["c",2]]"#
    );
    q.remove("a");
    assert_eq!(serde_json::to_string(&q).unwrap(), r#"[["c",2],["b",1]]"#);
    let d: DoublePriorityQueue<String, i32> = serde_json::from_str(r#"[["x",4],["y",2]]"#).unwrap();
    assert_eq!(
        (d.peek_min().map(|(_, p)| *p), d.peek_max().map(|(_, p)| *p)),
        (Some(2), Some(4))
    );
    let empty: PriorityQueue<String, i32> = serde_json::from_str("[]").unwrap();
    assert!(empty.is_empty());
}

#[test]
fn e129_e133_error_texts() {
    let error = |input: &str| {
        serde_json::from_str::<PriorityQueue<String, i32>>(input)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error(r#"{"a":1}"#),
        "invalid type: map, expected A priority queue at line 1 column 0"
    );
    assert_eq!(
        error("5"),
        "invalid type: integer `5`, expected A priority queue at line 1 column 1"
    );
    assert_eq!(
        error(r#"[["a"]]"#),
        "invalid length 1, expected a tuple of size 2 at line 1 column 6"
    );
    assert_eq!(
        error(r#"[["a",1,2]]"#),
        "trailing characters at line 1 column 9"
    );
}

#[test]
fn e134_duplicate_items_keep_the_last_pair_instead_of_panicking() {
    let q: PriorityQueue<String, i32> =
        serde_json::from_str(r#"[["a",1],["b",5],["a",9]]"#).unwrap();
    assert_eq!((q.len(), q.get_priority("a")), (2, Some(&9)));
    let d: DoublePriorityQueue<String, i32> = serde_json::from_str(r#"[["a",9],["a",1]]"#).unwrap();
    assert_eq!((d.len(), d.get_priority("a")), (1, Some(&1)));
}
