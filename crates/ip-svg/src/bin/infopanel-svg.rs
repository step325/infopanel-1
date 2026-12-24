//! The helper that reads SVG files apart from the program (`ip_svg`).

/// An allocation over the limit fails and ends the process, as wanted.
#[global_allocator]
static MEMORY: cap::Cap<std::alloc::System> =
    cap::Cap::new(std::alloc::System, ip_svg::helper::MEMORY_LIMIT);

fn main() {
    ip_svg::helper::main();
}
