use aoc::utils::read_input;
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_year_2025(c: &mut Criterion) {
    let mut group = c.benchmark_group("year_2025");

    macro_rules! bench_days {
        ($($day:ident: $number:literal => $module:ident),+ $(,)?) => {
            $(
                let $day = read_input(2025, $number);
                group.bench_function(stringify!($day), |b| b.iter(|| aoc::$module::run(&$day)));
            )+

            group.bench_function("solve_2025", |b| {
                b.iter(|| {
                    $(black_box(aoc::$module::run(&$day));)+
                });
            });
        };
    }

    bench_days! {
        day_01: 1 => year_2025_day_01,
        day_02: 2 => year_2025_day_02,
        day_03: 3 => year_2025_day_03,
        day_04: 4 => year_2025_day_04,
        day_05: 5 => year_2025_day_05,
        day_06: 6 => year_2025_day_06,
        day_07: 7 => year_2025_day_07,
        day_08: 8 => year_2025_day_08,
        day_09: 9 => year_2025_day_09,
        day_10: 10 => year_2025_day_10,
        day_11: 11 => year_2025_day_11,
        day_12: 12 => year_2025_day_12,
    }

    group.finish();
}

criterion_group!(benches, bench_year_2025);
criterion_main!(benches);
