#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use stm32f1xx_hal::{
    adc,
    flash::FlashExt,
    gpio::GpioExt,
    pac,
    prelude::*,
    rcc::{Config, RccExt},
    time::Hertz,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Access GPIO as Analog Input Single Conversion Poll");

    // Access STM32F103C8 peripherals
    let dp = pac::Peripherals::take().unwrap();

    // Access STM32F103C8 core peripherals (Cortex-M3)
    let cp = pac::CorePeripherals::take().unwrap();

    // Access FLASH peripheral to adjust 'wait states' during Clock configuration
    let mut flash = dp.FLASH.constrain();

    // Access Reset & Control Clock (RCC) peripheral for configuration
    let rcc = dp.RCC.constrain();

    // Create Reset & Control Clock (RCC) configuration
    let clock_config = Config::default()
        .use_hse(Hertz::MHz(8)) // Use 8MHz external crystal oscillator (HSE)
        .sysclk(Hertz::MHz(72)) // Set CPU frequency to 72MHz
        .hclk(Hertz::MHz(72)) // Set BUS frequency (SRAM and FLASH access path) to 72MHz
        .adcclk(Hertz::MHz(9)); // Set ADC frequency to 9MHz

    // Apply clock configuration to RCC and adjust flash memory wait states
    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    // Create a delay instance using the Cortex-M3 System Timer (SYST)
    let mut delay = Delay::new(cp.SYST, clocks.clocks.hclk().to_Hz());

    // Access ADC1 peripheral
    let mut adc1 = adc::Adc::new(dp.ADC1, &mut clocks);

    // Access GPIO Port A peripheral
    let mut gpioa = dp.GPIOA.split(&mut clocks);
    // Configure PA0 as an analog input
    let mut potentio = gpioa.pa0.into_analog(&mut gpioa.crl);

    // The program will run repeatedly in an infinite loop
    loop {
        // CPU commands ADC1 to read and convert the input voltage into a digital value
        let data: u16 = adc1.read(&mut potentio).unwrap();
        // Calculate the input voltage from the read digital value
        let voltage_input = 3.3f32 * data as f32 / 4095.0f32;
        // Send message to PC/laptop
        defmt::println!(
            "Digital value: {} || voltage input: {}V",
            data,
            voltage_input
        );
        // Wait for 200 ms
        delay.delay_ms(200);
    }
}
