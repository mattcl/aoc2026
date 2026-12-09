use std::env;

use aoc_plumbing::Problem;
use dusty_shed::DustyShed;
use foggy_forest::FoggyForest;
use fulminating_farmland::FulminatingFarmland;
use lava_flows::LavaFlows;
use obscured_airfield::ObscuredAirfield;
use perilous_pier::PerilousPier;
use rhythmic_factory::RhythmicFactory;
use word_pass::WordPass;
// import_marker

macro_rules! generate_cli {
    ($(($name:ident, $day:literal)),* $(,)?) => {
        pub fn run() -> anyhow::Result<()> {
            let day: u8 = env::var("AOC_DAY")?.parse()?;
            let input_file = env::var("AOC_INPUT")?;
            let input = std::fs::read_to_string(&input_file)?;
            match day {
                $(
                $day => {
                    let sln = $name::solve(&input)?;
                    println!(r#"{{"part_one": {}, "part_two": {}}}"#, sln.part_one, sln.part_two);
                },
                )*
                _ => { println!("\"not implemented\""); }
            }

            Ok(())
        }
    }
}

generate_cli! {
    (DustyShed, 1),
    (FulminatingFarmland, 2),
    (FoggyForest, 3),
    (PerilousPier, 4),
    (RhythmicFactory, 5),
    (ObscuredAirfield, 6),
    (LavaFlows, 7),
    (WordPass, 8),
    // command_marker
}
