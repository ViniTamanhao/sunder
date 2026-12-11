#![no_std]

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

wit_bindgen::generate!({ path: "../../wit", world: "storage-service" });

struct Service;

impl exports::sunder::demo::storage::Guest for Service {
    fn record_sample(sample: u16) -> Result<u32, ()> {
        let receipt = 200_000 + u32::from(sample);
        sunder::demo::protected_kv::put(8, receipt).map_err(|_| ())?;
        Ok(receipt)
    }
}

export!(Service);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
