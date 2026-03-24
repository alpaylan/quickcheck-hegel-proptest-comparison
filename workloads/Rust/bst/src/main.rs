use bst::{implementation::Tree, spec};
use hegel::{HealthCheck, Hegel, Settings};
use proptest::test_runner::{Config, TestCaseError, TestRunner};
use std::time::Duration;

fn run_hegel(property: &str) {
    let num_tests = 200_00;
    let settings = Settings::new()
        .test_cases(num_tests)
        .suppress_health_check([HealthCheck::FilterTooMuch]);

    Hegel::new(|tc| {
        let Some((_sample, result)) = bst::strategies::hegel::draw_case(property, &tc) else {
            panic!("Unknown property: {}", property);
        };
        match result {
            Some(true) => {}
            Some(false) => panic!("Property failed: {}", property),
            None => tc.assume(false),
        }
    })
    .settings(settings)
    .run();
}

fn run_proptest(property: &str) {
    let Some(strategy) = bst::strategies::proptest::strategy_for(property) else {
        panic!("Unknown property: {}", property);
    };

    let num_tests = 200_00_u32;
    let mut runner = TestRunner::new(Config {
        cases: num_tests,
        max_global_rejects: num_tests.saturating_mul(20),
        ..Config::default()
    });

    let result = runner.run(&strategy, |(_sample, outcome)| match outcome {
        Some(true) => Ok(()),
        Some(false) => Err(TestCaseError::fail(format!(
            "Property failed: {}",
            property
        ))),
        None => Err(TestCaseError::reject("discarded by property")),
    });

    if let Err(err) = result {
        panic!("proptest failed for {}: {}", property, err);
    }
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Available tools: quickcheck, hegel, proptest");
        eprintln!(
            "For available properties, check https://github.com/alpaylan/etna-cli/blob/main/docs/workloads/bst.md"
        );
        return;
    }
    let tool = args[1].as_str();
    let property = args[2].as_str();

    let num_tests = 200_00;
    let mut qc = quickcheck::QuickCheck::new()
        .tests(num_tests)
        .max_tests(num_tests * 2)
        .max_time(Duration::from_secs(60 * 60));

    match tool {
        "quickcheck" => {
            let result = match property {
                "InsertValid" => {
                    qc.quicktest(spec::prop_insert_valid as fn(Tree, i32, i32) -> Option<bool>)
                }
                "DeleteValid" => {
                    qc.quicktest(spec::prop_delete_valid as fn(Tree, i32) -> Option<bool>)
                }
                "UnionValid" => {
                    qc.quicktest(spec::prop_union_valid as fn(Tree, Tree) -> Option<bool>)
                }
                "InsertPost" => {
                    qc.quicktest(spec::prop_insert_post as fn(Tree, i32, i32, i32) -> Option<bool>)
                }
                "DeletePost" => {
                    qc.quicktest(spec::prop_delete_post as fn(Tree, i32, i32) -> Option<bool>)
                }
                "UnionPost" => {
                    qc.quicktest(spec::prop_union_post as fn(Tree, Tree, i32) -> Option<bool>)
                }
                "InsertModel" => {
                    qc.quicktest(spec::prop_insert_model as fn(Tree, i32, i32) -> Option<bool>)
                }
                "DeleteModel" => {
                    qc.quicktest(spec::prop_delete_model as fn(Tree, i32) -> Option<bool>)
                }
                "UnionModel" => {
                    qc.quicktest(spec::prop_union_model as fn(Tree, Tree) -> Option<bool>)
                }
                "InsertInsert" => qc.quicktest(
                    spec::prop_insert_insert as fn(Tree, i32, i32, i32, i32) -> Option<bool>,
                ),
                "InsertDelete" => qc
                    .quicktest(spec::prop_insert_delete as fn(Tree, i32, i32, i32) -> Option<bool>),
                "InsertUnion" => qc
                    .quicktest(spec::prop_insert_union as fn(Tree, Tree, i32, i32) -> Option<bool>),
                "DeleteInsert" => qc
                    .quicktest(spec::prop_delete_insert as fn(Tree, i32, i32, i32) -> Option<bool>),
                "DeleteDelete" => {
                    qc.quicktest(spec::prop_delete_delete as fn(Tree, i32, i32) -> Option<bool>)
                }
                "DeleteUnion" => {
                    qc.quicktest(spec::prop_delete_union as fn(Tree, Tree, i32) -> Option<bool>)
                }
                "UnionDeleteInsert" => qc.quicktest(
                    spec::prop_union_delete_insert as fn(Tree, Tree, i32, i32) -> Option<bool>,
                ),
                "UnionUnionIdempotent" => {
                    qc.quicktest(spec::prop_union_union_idempotent as fn(Tree) -> Option<bool>)
                }
                "UnionUnionAssoc" => qc.quicktest(
                    spec::prop_union_union_assoc as fn(Tree, Tree, Tree) -> Option<bool>,
                ),
                _ => panic!("Unknown property: {}", property),
            };
            result.print_status();
        }
        "hegel" => run_hegel(property),
        "proptest" => run_proptest(property),
        _ => panic!("Unknown tool: {}", tool),
    }
}
