use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Duration;
use ttl_queue::TtlQueue;

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("push_back and pop_front (Duration::MAX)", |b| {
        let mut queue = TtlQueue::new(Duration::MAX);
        b.iter(|| {
            queue.push_back(black_box(10));
            black_box(queue.pop_front());
        });
    });

    c.bench_function("refresh_and_push_back and pop_front (Duration::MAX)", |b| {
        let mut queue = TtlQueue::new(Duration::MAX);
        b.iter(|| {
            queue.refresh_and_push_back(black_box(10));
            black_box(queue.pop_front());
        });
    });

    c.bench_function("refresh_and_push_back (Duration::ZERO)", |b| {
        let mut queue = TtlQueue::new(Duration::ZERO);
        b.iter(|| {
            queue.refresh_and_push_back(black_box(10));
        });
    });

    let mut group = c.benchmark_group("push_back, then refresh (Duration::ZERO)");
    for (i, elements) in [100, 1000].iter().enumerate() {
        group.throughput(Throughput::Elements(*elements));
        group.bench_with_input(format!("test {i}"), elements, |b, &elems| {
            let mut queue = TtlQueue::new(Duration::ZERO);
            b.iter(|| {
                for i in 0..elems {
                    queue.push_back(black_box(i));
                }

                queue.refresh();
            });
        });
    }
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
