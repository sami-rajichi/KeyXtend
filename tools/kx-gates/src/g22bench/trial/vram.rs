//! A worker's dedicated card memory, the figure Task Manager shows: Windows' `GPU Process Memory` counters, `Dedicated
//! Usage`, summed over every instance whose name carries the worker's pid. It needs no handle to the worker.
#![cfg(windows)]

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::{PCWSTR, w};

use super::peaks::mb;

/// The counter, in bytes, over every instance.
const COUNTER: PCWSTR = w!(r"\GPU Process Memory(*)\Dedicated Usage");
/// The counters' name in an error.
const COUNTERS: &str = "Windows' GPU Process Memory counters";
/// An instance's name: this mark, the pid, then the adapter after this split, as `pid_4120_luid_0x0_0xC9F2_phys_0`.
const PID_MARK: &str = "pid_";
const SPLIT: char = '_';

/// One counter instance: its name and its bytes.
pub(super) type Instance = (String, i64);

/// The worker `pid`'s dedicated card memory now, in MB rounded up; an error when no instance names it.
pub(super) fn dedicated_mb(pid: u32) -> Result<u32, String> {
    let bytes = of_pid(&instances()?, pid)
        .ok_or_else(|| format!("{COUNTERS} name no instance of the worker"))?;
    Ok(mb(usize::try_from(bytes).unwrap_or(usize::MAX)))
}

/// The bytes of every instance in `list` whose name carries `pid`, summed; `None` when none does.
pub(super) fn of_pid(list: &[Instance], pid: u32) -> Option<u64> {
    let mine = list.iter().filter(|(name, _)| pid_of(name) == Some(pid));
    mine.fold(None, |sum, (_, bytes)| {
        let bytes = u64::try_from(*bytes).unwrap_or(0);
        Some(sum.unwrap_or(0_u64).saturating_add(bytes))
    })
}

/// The pid an instance's name carries, read whole, so `pid_412_` never passes for 4120.
fn pid_of(name: &str) -> Option<u32> {
    name.strip_prefix(PID_MARK)?
        .split(SPLIT)
        .next()?
        .parse()
        .ok()
}

/// An open counter query, closed when dropped.
struct Query(PDH_HQUERY);

impl Drop for Query {
    #[allow(unsafe_code, reason = "Closes the query this guard alone owns.")]
    fn drop(&mut self) {
        // SAFETY: the query is open, and only this guard closes it, once.
        unsafe { PdhCloseQuery(self.0) };
    }
}

/// Every instance of the counter, collected once now.
#[allow(
    unsafe_code,
    reason = "Performance counter calls on a query the guard owns."
)]
pub(super) fn instances() -> Result<Vec<Instance>, String> {
    let mut query = PDH_HQUERY::default();
    // SAFETY: the call writes a fresh query handle into the local.
    status(unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &raw mut query) })?;
    let query = Query(query);
    let mut counter = PDH_HCOUNTER::default();
    // SAFETY: the query is open, the path a static wide string, and the call writes a counter handle into the local.
    status(unsafe { PdhAddEnglishCounterW(query.0, COUNTER, 0, &raw mut counter) })?;
    // SAFETY: the query is open and holds the counter.
    status(unsafe { PdhCollectQueryData(query.0) })?;
    // The counter belongs to the query, which stays open until this returns.
    list(counter)
}

/// The counter's instances as collected, read into a buffer of the size it asks for.
#[allow(
    unsafe_code,
    reason = "Reads the counter's list into a buffer of the size it asked for."
)]
fn list(counter: PDH_HCOUNTER) -> Result<Vec<Instance>, String> {
    let (mut size, mut count) = (0_u32, 0_u32);
    // SAFETY: with no buffer, the call only writes the size and count it needs into the two locals.
    let asked = unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &raw mut size, &raw mut count, None)
    };
    if asked != PDH_MORE_DATA {
        return status(asked).map(|()| Vec::new());
    }
    let room = usize::try_from(size).map_err(|e| e.to_string())?;
    let each = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let mut items = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); room.div_ceil(each)];
    let at = Some(items.as_mut_ptr());
    // SAFETY: `items` is aligned for the items and holds at least `size` bytes, which `size` tells the call; the names
    // it writes point into `items`, which outlives their reads below.
    status(unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &raw mut size, &raw mut count, at)
    })?;
    let count = usize::try_from(count).map_err(|e| e.to_string())?;
    let filled = items
        .get(..count)
        .ok_or_else(|| format!("{COUNTERS}: more items than room"))?;
    filled.iter().map(item).collect()
}

/// One item's instance name and bytes; a value the counter could not read is an error.
#[allow(unsafe_code, reason = "Reads a name and a union the counter wrote.")]
fn item(i: &PDH_FMT_COUNTERVALUE_ITEM_W) -> Result<Instance, String> {
    let read = i.FmtValue.CStatus;
    if read != PDH_CSTATUS_VALID_DATA && read != PDH_CSTATUS_NEW_DATA {
        return Err(format!("{COUNTERS}: an instance's status {read:#x}"));
    }
    // SAFETY: the name points into the buffer the call wrote, which is still alive, and ends with a zero.
    let name = unsafe { i.szName.to_string() }.map_err(|e| format!("{COUNTERS}: {e}"))?;
    // SAFETY: the list was asked for as `PDH_FMT_LARGE`, so the union holds its large value.
    Ok((name, unsafe { i.FmtValue.Anonymous.largeValue }))
}

/// `code` as a result: success, or an error naming the counters and the code.
fn status(code: u32) -> Result<(), String> {
    if code == ERROR_SUCCESS.0 {
        Ok(())
    } else {
        Err(format!("{COUNTERS}: status {code:#x}"))
    }
}
