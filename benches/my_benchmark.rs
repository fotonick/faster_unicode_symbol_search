use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

use std::process::Command;

use faster_unicode_symbol_search::search::search_symbols;

pub fn bench_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("search");
    group.sample_size(20);

    for input in ["rarr", "µ", "capital delta", "e a"].iter() {
        group.bench_with_input(BenchmarkId::new("search_symbols", input), input, |b, s| {
            b.iter(|| search_symbols(black_box(s)))
        });
    }

    group.finish();
}

pub fn bench_program(c: &mut Criterion) {
    let mut group = c.benchmark_group("program");
    group.sample_size(20);

    Command::new("cargo")
        .arg("build")
        .arg("--release")
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    for input in ["rarr", "µ", "capital delta"].iter() {
        group.bench_with_input(
            BenchmarkId::new("target/release/fuss", input),
            input,
            |b, input| {
                b.iter(|| {
                    Command::new("target/release/fuss")
                        .arg(black_box(input))
                        .output()
                        .unwrap()
                })
            },
        );
    }

    group.finish();
}

pub fn bench_orig_uss(c: &mut Criterion) {
    let mut group = c.benchmark_group("python");
    group.sample_size(10);

    for input in ["rarr", "sigma", "µ"].iter() {
        group.bench_with_input(BenchmarkId::new("unicode_symbols_search.py", input), input, |b, input| b.iter(|| Command::new("python3").arg("../unicode-symbols-search/unicode_symbols_search/unicode_symbols_search.py").arg(black_box(input)).output().unwrap()));
    }

    group.finish();
}

criterion_group!(benches, bench_search, bench_program, bench_orig_uss);
criterion_main!(benches);
