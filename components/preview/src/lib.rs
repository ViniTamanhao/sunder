#![no_std]

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

wit_bindgen::generate!({ path: "../../wit", world: "preview" });

struct Service;

impl exports::sunder::demo::storage::Guest for Service {
    fn record_sample(sample: u16) -> Result<u32, ()> {
        if sample > 100 {
            return Err(());
        }
        let percent = u32::from(sample);
        Ok(percent)
    }
}

export!(Service);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
