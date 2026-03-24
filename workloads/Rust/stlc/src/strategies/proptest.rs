use crate::{
    implementation::{Expr, Typ},
    spec,
    strategies::bespoke::ExprOpt,
};
use proptest::prelude::*;

fn typ_strategy() -> BoxedStrategy<Typ> {
    Just(Typ::TBool)
        .prop_recursive(4, 32, 2, |inner| {
            (inner.clone(), inner).prop_map(|(t1, t2)| Typ::TFun(Box::new(t1), Box::new(t2)))
        })
        .boxed()
}

fn expr_strategy() -> BoxedStrategy<Expr> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Expr::Bool),
        (0_i32..6_i32).prop_map(Expr::Var),
    ];

    leaf.prop_recursive(6, 64, 2, |inner| {
        prop_oneof![
            (typ_strategy(), inner.clone()).prop_map(|(typ, body)| Expr::Abs(typ, Box::new(body))),
            (inner.clone(), inner).prop_map(|(func, arg)| Expr::App(Box::new(func), Box::new(arg))),
        ]
    })
    .boxed()
}

pub fn strategy_for(property: &str) -> Option<BoxedStrategy<(String, Option<bool>)>> {
    let strategy = match property {
        "SinglePreserve" => expr_strategy()
            .prop_map(|expr| {
                let sample = format!("{}", expr);
                (sample, spec::prop_single_preserve(ExprOpt(Some(expr))))
            })
            .boxed(),
        "MultiPreserve" => expr_strategy()
            .prop_map(|expr| {
                let sample = format!("{}", expr);
                (sample, spec::prop_multi_preserve(ExprOpt(Some(expr))))
            })
            .boxed(),
        _ => return None,
    };

    Some(strategy)
}
