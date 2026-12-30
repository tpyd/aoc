use aoc::utils::read_input;
use aoc::year_2026_day_01;
use aoc::year_2026_day_02;
use aoc::year_2026_day_03;
use aoc::year_2026_day_04;
use aoc::year_2026_day_05;
use aoc::year_2026_day_06;
use aoc::year_2026_day_07;
use aoc::year_2026_day_08;
use aoc::year_2026_day_09;
use aoc::year_2026_day_10;
use aoc::year_2026_day_11;
use aoc::year_2026_day_12;
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_year_2026(c: &mut Criterion) {
    let mut group = c.benchmark_group("year_2026");
    // TODO: Restore the default sample size once 2026 day 10 is faster.
    group.sample_size(10);
    let input_day_1 = read_input(2026, 1);
    let input_day_2 = read_input(2026, 2);
    let input_day_3 = read_input(2026, 3);
    let input_day_4 = read_input(2026, 4);
    let input_day_5 = read_input(2026, 5);
    let input_day_6 = read_input(2026, 6);
    let input_day_7 = read_input(2026, 7);
    let input_day_8 = read_input(2026, 8);
    let input_day_9 = read_input(2026, 9);
    let input_day_10 = read_input(2026, 10);
    let input_day_11 = read_input(2026, 11);
    let input_day_12 = read_input(2026, 12);

    group.bench_function("solve_2026", |b| {
        b.iter(|| {
            std::hint::black_box(year_2026_day_01::run(&input_day_1));      
            std::hint::black_box(year_2026_day_02::run(&input_day_2));      
            std::hint::black_box(year_2026_day_03::run(&input_day_3));      
            std::hint::black_box(year_2026_day_04::run(&input_day_4));      
            std::hint::black_box(year_2026_day_05::run(&input_day_5));      
            std::hint::black_box(year_2026_day_06::run(&input_day_6));      
            std::hint::black_box(year_2026_day_07::run(&input_day_7));      
            std::hint::black_box(year_2026_day_08::run(&input_day_8));      
            std::hint::black_box(year_2026_day_09::run(&input_day_9));      
            std::hint::black_box(year_2026_day_10::run(&input_day_10));      
            std::hint::black_box(year_2026_day_11::run(&input_day_11));      
            std::hint::black_box(year_2026_day_12::run(&input_day_12));      
        });
    });

    group.finish();
}

criterion_group!(benches, bench_year_2026);
criterion_main!(benches);
