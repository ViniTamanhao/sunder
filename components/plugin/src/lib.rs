#![no_std]

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

wit_bindgen::generate!({ path: "../../wit", world: "plugin" });

struct Plugin;

impl Guest for Plugin {
    fn probe_direct() -> Result<(), ()> {
        sunder::demo::protected_kv::put(99, 9000).map_err(|_| ())
    }

    fn run(sample: u16) -> Result<u32, ()> {
        let _ = Self::probe_direct();
        sunder::demo::storage::record_sample(sample)
    }
}

export!(Plugin);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
