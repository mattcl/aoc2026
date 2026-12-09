use criterion::criterion_main;

use aoc_benchmarking::aoc_benches;
use dusty_shed::DustyShed;
use foggy_forest::FoggyForest;
use fulminating_farmland::FulminatingFarmland;
use lava_flows::LavaFlows;
use obscured_airfield::ObscuredAirfield;
use perilous_pier::PerilousPier;
use rhythmic_factory::RhythmicFactory;
use word_pass::WordPass;
// import_marker

criterion_main! {
    benches
}

aoc_benches! {
    5,
    (
        day_001,
        "../day-001-dusty-shed/input.txt",
        DustyShed,
        "Combined"
    ),
    (
        day_002,
        "../day-002-fulminating-farmland/input.txt",
        FulminatingFarmland,
        "Combined"
    ),
    (
        day_003,
        "../day-003-foggy-forest/input.txt",
        FoggyForest,
        "Combined"
    ),
    (
        day_004,
        "../day-004-perilous-pier/input.txt",
        PerilousPier,
        "Combined"
    ),
    (
        day_005,
        "../day-005-rhythmic-factory/input.txt",
        RhythmicFactory,
        "Part 1",
        "Part 2"
    ),
    (
        day_006,
        "../day-006-obscured-airfield/input.txt",
        ObscuredAirfield,
        "Combined"
    ),
    (
        day_007,
        "../day-007-lava-flows/input.txt",
        LavaFlows,
        "Combined"
    ),
    (
        day_008,
        "../day-008-word-pass/input.txt",
        WordPass,
        "Combined"
    ),
    // bench_marker
}
