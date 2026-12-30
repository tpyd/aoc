use aoc::utils::read_input;
use aoc::year_2026_day_10;
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_year_2026_day_10(c: &mut Criterion) {
    let mut group = c.benchmark_group("year_2026_day_10");
    // TODO: Restore the default sample size once 2026 day 10 is faster.
    group.sample_size(10);
    let input = read_input(2026, 10);

    group.bench_function("solve", |b| b.iter(|| year_2026_day_10::run(&input)));

    group.finish();
}

criterion_group!(benches, bench_year_2026_day_10);
criterion_main!(benches);
