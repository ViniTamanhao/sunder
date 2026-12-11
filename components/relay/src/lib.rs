#![no_std]

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

wit_bindgen::generate!({ path: "../../wit", world: "relay" });

struct Relay;

impl exports::sunder::demo::storage::Guest for Relay {
    fn record_sample(sample: u16) -> Result<u32, ()> {
        sunder::demo::storage::record_sample(sample)
    }
}

export!(Relay);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
