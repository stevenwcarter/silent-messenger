use anyhow::Result;

use display_interface::DisplayError;
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::i2c::*;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::prelude::*;

use embedded_graphics::{image::Image, image::ImageRaw, pixelcolor::BinaryColor, prelude::*};
use embedded_hal::i2c::I2c as EmbeddedI2c;

use ssd1306::{mode::BufferedGraphicsMode, prelude::*, I2CDisplayInterface, Ssd1306};

fn main() -> Result<()> {
    // 1. Link patches to the ESP-IDF system
    esp_idf_svc::sys::link_patches();

    // 2. Take the Peripherals (Safe Rust wrapper around chip hardware)
    let peripherals = Peripherals::take()?;
    let pins = peripherals.pins;

    // 3. Initialize the I2C Driver
    // We are using GPIO 4 (SDA) and GPIO 5 (SCL) as defined in our wiring plan.
    let i2c = peripherals.i2c0;
    let sda = pins.gpio4;
    let scl = pins.gpio5;

    let config = I2cConfig::new().baudrate(400.kHz().into());
    let i2c_driver = I2cDriver::new(i2c, sda, scl, &config)?;

    // 4. Initialize the Display Interface
    let interface = I2CDisplayInterface::new(i2c_driver);

    // 5. Initialize the SSD1306 Driver (Buffered Mode for graphics)
    // NOTE: If you have a 1.3" SH1106 display and the image is shifted,
    // change the following line to use `Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0).into_buffered_graphics_mode();`
    // Many 1.3" displays are actually SH1106 but often compatible enough with SSD1306.
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().unwrap();
    display.clear(BinaryColor::Off).unwrap();

    // 6. Demo: Draw a test Bitmap
    // We create a fake 1024-byte array (checkerboard pattern) to prove the interface works.
    let mut demo_data = [0u8; 1024];
    for (i, byte) in demo_data.iter_mut().enumerate() {
        // Create a striping pattern
        *byte = if i % 2 == 0 { 0xAA } else { 0x55 };
    }

    println!("Drawing Bitmap...");
    draw_bitmap(&mut display, &demo_data).expect("Failed to draw");

    // Keep the main thread alive
    loop {
        FreeRtos::delay_ms(1000);
    }
}

/// The specific interface you requested.
/// Accepts 1024 bytes (128 columns * 64 rows / 8 bits per byte).
/// Each bit is a pixel.
fn draw_bitmap<DI, SIZE>(
    display: &mut Ssd1306<I2CInterface<DI>, SIZE, BufferedGraphicsMode<SIZE>>,
    data: &[u8; 1024],
) -> Result<(), DisplayError>
where
    DI: EmbeddedI2c, // Helper trait for the I2C driver
    SIZE: ssd1306::size::DisplaySize,
{
    // 1. Wrap the raw byte array in an Embedded-Graphics "ImageRaw" object
    // "BinaryColor" means 1 bit per pixel. width is 128.
    let raw_image = ImageRaw::<BinaryColor>::new(data, 128);

    // 2. Create an Image object positioned at 0,0
    let image = Image::new(&raw_image, Point::zero());

    // 3. Draw it to the display buffer
    image.draw(display)?;

    // 4. Flush the buffer to the actual screen hardware
    display.flush()?;

    Ok(())
}

// fn main() {
//     // It is necessary to call this function once. Otherwise, some patches to the runtime
//     // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
//     esp_idf_svc::sys::link_patches();
//
//     // Bind the log crate to the ESP Logging facilities
//     esp_idf_svc::log::EspLogger::initialize_default();
//
//     log::info!("Hello, world!");
// }

// #[link_section = ".rodata"]
// static FORCE_RODATA: u8 = 0;
