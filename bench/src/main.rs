//! Runs one benchmark cell and prints one JSON line on stdout.
//! Usage: heapdex-bench <family> <contender> <workload> <n>
//! Families: pq, dpq. `list <n,n,...>` prints every measured cell.
//! `pair <family> <a> <b> <workload> <n> <samples>` measures two contenders in turn in one process,
//! so that whatever else the machine does falls on both; the driver is bench/sweep.mjs.

mod cell;
mod queues;
mod workloads;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("list") {
        let sizes: Vec<usize> = args
            .get(1)
            .unwrap_or_else(|| fail("usage: heapdex-bench list <n,n,...>"))
            .split(',')
            .map(|s| s.parse().unwrap_or_else(|_| fail("sizes must be integers")))
            .collect();
        for line in cell::all_cells(&sizes) {
            println!("{line}");
        }
        return;
    }
    if args.first().map(String::as_str) == Some("pair") {
        let [_, family, a, b, workload, n, samples] = args.as_slice() else {
            fail("usage: heapdex-bench pair <family> <a> <b> <workload> <n> <samples>")
        };
        let [n, samples] = [n, samples].map(|s| {
            s.parse()
                .unwrap_or_else(|_| fail("n and samples must be integers"))
        });
        pair(family, [a, b], workload, n, samples);
        return;
    }
    let [family, contender, workload, n] = args.as_slice() else {
        eprintln!("usage: heapdex-bench <family> <contender> <workload> <n> | list <n,n,...>");
        std::process::exit(2);
    };
    let n: usize = n.parse().unwrap_or_else(|_| fail("n must be an integer"));
    let job = cell::job(family, contender, workload, n)
        .unwrap_or_else(|| fail(&format!("unknown cell {family}/{contender}/{workload}")));
    let ops = job.ops();
    job.run(); // warm-up
    let samples: Vec<f64> = (0..cell::SAMPLES)
        .map(|_| job.run().as_nanos() as f64 / ops as f64)
        .collect();
    println!(
        "{{\"family\":\"{family}\",\"contender\":\"{contender}\",\"version\":\"{}\",\"workload\":\"{workload}\",\"n\":{n},\"ops\":{ops},\"nsPerOp\":{:.3},\"samples\":{}}}",
        cell::version(contender),
        median(samples),
        cell::SAMPLES
    );
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn pair(family: &str, contenders: [&str; 2], workload: &str, n: usize, samples: usize) {
    let jobs = contenders.map(|contender| {
        cell::job(family, contender, workload, n)
            .unwrap_or_else(|| fail(&format!("unknown cell {family}/{contender}/{workload}")))
    });
    let mut times = [Vec::new(), Vec::new()];
    for round in 0..=samples {
        // The order changes every round, and the first round warms up.
        for side in [round % 2, 1 - round % 2] {
            let ns = jobs[side].run().as_nanos() as f64 / jobs[side].ops() as f64;
            if round > 0 {
                times[side].push(ns);
            }
        }
    }
    let [a, b] = times.map(median);
    println!(
        "{{\"family\":\"{family}\",\"workload\":\"{workload}\",\"n\":{n},\"a\":\"{}\",\"b\":\"{}\",\"nsA\":{a:.3},\"nsB\":{b:.3},\"samples\":{samples}}}",
        contenders[0], contenders[1]
    );
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}
