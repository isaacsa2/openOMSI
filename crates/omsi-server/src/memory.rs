//! What of the server's own memory is in use, once a minute, and a leak with the code behind it.

/// Above this the code behind what stays is noted all the time: a server that fills 8 GB in an
/// hour and a half grows too slowly for `omsi_heap::Watch` to call it a leak.
const TRACED_FROM: u64 = 2_000_000_000;

pub(crate) fn minute(leaks: &mut omsi_heap::Watch) {
    let used = omsi_heap::live().total();
    let forced = used > TRACED_FROM || omsi_cfg::flags::OMSI_HEAP_WATCH.is_set();
    log::info!("memory: {} MB in use", used / 1_000_000);
    leaks.minute(used, forced, |text| log::warn!("memory: {text}"));
}
