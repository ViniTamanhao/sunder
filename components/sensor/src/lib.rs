#![no_std]

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

wit_bindgen::generate!({ path: "../../wit", world: "sensor" });

struct Sensor;

impl Guest for Sensor {
    fn run(sample: u16) -> Result<u32, ()> {
        // Example 12-bit ADC. Wet at 900, dry at 3100. Clamp valid extremes.
        if sample > 4095 {
            return Err(());
        }
        let wet = 3100 - sample.clamp(900, 3100);
        let percent = (u32::from(wet) * 100 + 1100) / 2200;
        sunder::demo::storage::record_sample(percent as u16)
    }
}

export!(Sensor);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
