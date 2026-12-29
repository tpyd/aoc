use aoc::utils::read_input;
use aoc::year_2026_day_11;
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_year_2026_day_11(c: &mut Criterion) {
    let mut group = c.benchmark_group("year_2026_day_11");
    let input = read_input(2026, 11);

    group.bench_function("solve", |b| b.iter(|| year_2026_day_11::run(&input)));

    group.finish();
}

criterion_group!(benches, bench_year_2026_day_11);
criterion_main!(benches);
