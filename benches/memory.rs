use aoc::utils::read_input;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

struct TrackingAllocator;

#[global_allocator]
static ALLOCATOR: TrackingAllocator = TrackingAllocator;

#[derive(Clone, Copy, Default)]
struct Usage {
    live: usize,
    peak: usize,
}

thread_local! {
    // A const Cell with no destructor keeps allocator callbacks allocation-free.
    static USAGE: Cell<Option<Usage>> = const { Cell::new(None) };
}

fn resize(old: usize, new: usize) {
    USAGE.with(|slot| {
        if let Some(mut usage) = slot.get() {
            usage.live = usage.live.saturating_sub(old).saturating_add(new);
            usage.peak = usage.peak.max(usage.live);
            slot.set(Some(usage));
        }
    });
}

// SAFETY: Each operation forwards the original pointer, layout and size to
// System. Accounting never accesses the allocation or changes the result.
unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            resize(0, layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc_zeroed(layout);
        if !ptr.is_null() {
            resize(0, layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        resize(layout.size(), 0);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let result = System.realloc(ptr, layout, size);
        if !result.is_null() {
            resize(layout.size(), size);
        }
        result
    }
}

fn peak<T>(run: impl FnOnce() -> T) -> usize {
    USAGE.set(Some(Usage::default()));
    let result = black_box(run());
    let peak = USAGE.take().unwrap().peak;
    drop(result);
    peak
}

fn format_bytes(bytes: usize) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut size = bytes as f64;
    let mut unit = "B";
    for next in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if size < 1024.0 {
            break;
        }
        size /= 1024.0;
        unit = next;
    }
    format!("{size:.2} {unit}")
}

fn main() {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench" && arg != "--test")
        .collect();
    let usage = "Usage: cargo bench --bench memory -- <year> [day]";
    let (year, day) = match args.as_slice() {
        [year] => (year.parse::<usize>().expect(usage), None),
        [year, day] => (
            year.parse().expect(usage),
            Some(day.parse::<usize>().expect(usage)),
        ),
        [] => {
            println!("{usage}");
            return;
        }
        _ => panic!("{usage}"),
    };

    println!(
        "Year Day  {:>12}  {:>15}  {:>12}",
        "Input", "Peak extra heap", "Input + peak"
    );
    let mut found = false;
    macro_rules! days {
        ($($y:literal, $d:literal => $module:ident;)+) => {
            $(
                if year == $y && day.is_none_or(|n| n == $d) {
                    found = true;
                    let input = read_input(year, $d);
                    let peak = peak(|| aoc::$module::run(&input));
                    println!(
                        "{year}  {:02}  {:>12}  {:>15}  {:>12}",
                        $d, format_bytes(input.len()), format_bytes(peak), format_bytes(input.len() + peak)
                    );
                }
            )+
        };
    }

    days! {
        2015, 1 => year_2015_day_01;
        2015, 2 => year_2015_day_02;
        2015, 3 => year_2015_day_03;
        2015, 4 => year_2015_day_04;
        2025, 1 => year_2025_day_01;
        2025, 2 => year_2025_day_02;
        2025, 3 => year_2025_day_03;
        2025, 4 => year_2025_day_04;
        2025, 5 => year_2025_day_05;
        2025, 6 => year_2025_day_06;
        2025, 7 => year_2025_day_07;
        2025, 8 => year_2025_day_08;
        2025, 9 => year_2025_day_09;
        2025, 10 => year_2025_day_10;
        2025, 11 => year_2025_day_11;
        2025, 12 => year_2025_day_12;
        2026, 1 => year_2026_day_01;
        2026, 2 => year_2026_day_02;
        2026, 3 => year_2026_day_03;
        2026, 4 => year_2026_day_04;
        2026, 5 => year_2026_day_05;
        2026, 6 => year_2026_day_06;
        2026, 7 => year_2026_day_07;
        2026, 8 => year_2026_day_08;
        2026, 9 => year_2026_day_09;
        2026, 10 => year_2026_day_10;
        2026, 11 => year_2026_day_11;
        2026, 12 => year_2026_day_12;
    }
    assert!(found, "No matching solution. {usage}");
}
