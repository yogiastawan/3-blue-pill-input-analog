#![no_std]
#![no_main]

use core::sync::atomic::AtomicI16;
use core::sync::atomic::Ordering;

use cortex_m::delay;
use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::adc::SampleTime;
use stm32f1xx_hal::gpio::PinExt;
use stm32f1xx_hal::pac::Interrupt;
use stm32f1xx_hal::pac::interrupt;
use stm32f1xx_hal::{adc, pac, prelude::*, rcc::Config, time::Hertz};

// Global variable to store the ADC value. Uses an atomic type to prevent
// race conditions when data is modified in the interrupt and read in the main loop.
static ADC_VALUE: AtomicI16 = AtomicI16::new(0);

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Access GPIO as Analog Input Single Conversion Interrupt");

    // Accessing STM32F103C8 peripherals
    let dp = pac::Peripherals::take().unwrap();

    // Accessing STM32F103C8 core peripherals (Cortex-M3)
    let cp = pac::CorePeripherals::take().unwrap();

    // Accessing FLASH peripheral to adjust 'wait states' during Clock configuration.
    let mut flash = dp.FLASH.constrain();

    // Accessing Reset & Control Clock (RCC) peripheral for configuration
    let rcc = dp.RCC.constrain();

    // Creating Reset & Control Clock (RCC) configuration
    let clock_config = Config::default()
        // Use 8MHz external crystal oscillator (HSE)
        .use_hse(Hertz::MHz(8))
        // Set CPU frequency to 72MHz
        .sysclk(Hertz::MHz(72))
        // Set BUS frequency (SRAM and FLASH access path) to 72MHz
        .hclk(Hertz::MHz(72))
        // Set ADC frequency to 9MHz
        .adcclk(Hertz::MHz(9));

    // Apply clock configuration to RCC and adjust flash memory wait states
    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    // Create a delay instance using the Cortex-M3 System Timer (SYST).
    let mut delay = delay::Delay::new(cp.SYST, clocks.clocks.hclk().to_Hz());

    // Initialize ADC1 peripheral
    let mut adc1 = adc::Adc::new(dp.ADC1, &mut clocks);

    // Enable End of Conversion (EOC) interrupt on ADC1
    adc1.enable_eoc_interrupt();

    // Configure GPIO PA0 as Analog Input
    let mut gpioa = dp.GPIOA.split(&mut clocks);
    let potentio = gpioa.pa0.into_analog(&mut gpioa.crl);

    // Set ADC sample time for channel PA0 to default
    adc1.set_channel_sample_time(potentio.pin_id(), SampleTime::default());

    // Enable ADC1_2 interrupts in the NVIC.
    unsafe {
        pac::NVIC::unmask(Interrupt::ADC1_2);
    }

    // Access the ADC1 register pointer directly
    let adc_reg = unsafe { &*pac::ADC1::ptr() };

    // Set the ADC channel to be converted. Here using PA0 which corresponds to channel 0.
    adc_reg
        .sqr3()
        .modify(|_, w| unsafe { w.sq1().bits(potentio.pin_id()) });

    loop {
        // Send message to PC/laptop
        defmt::println!("Main program");

        // CPU commands ADC1 to start conversion
        adc_reg.cr2().modify(|_, w| w.swstart().set_bit());

        // Load value from global variable ADC_VALUE and calculate voltage
        let val = ADC_VALUE.load(Ordering::Relaxed);
        let voltage = (val as f32 / 4095.0) * 3.3;

        // Send results to PC/laptop
        defmt::println!("Raw Avg: {} | Volt: {}V", val, voltage);

        // Wait for 200ms
        delay.delay_ms(200);
    }
}

// Interrupt Handler: function executed by the CPU when the ADC sends an interrupt signal.
// Function name must match the interrupt vector: Since we use ADC1_2 interrupt, the name is ADC1_2.
#[interrupt]
fn ADC1_2() {
    // Send message to PC/laptop
    defmt::println!("Interrupt ADC");

    // Access the ADC1 register pointer directly
    let adc_reg = unsafe { &*pac::ADC1::ptr() };

    // Check if ADC1 triggered the interrupt due to EOC (End of Conversion) or other factors.
    if adc_reg.sr().read().eoc().bit_is_set() {
        // Read value from ADC1 Data Register (DR)
        let val = adc_reg.dr().read().bits();
        // Store the ADC value into global variable ADC_VALUE
        ADC_VALUE.store(val as i16, Ordering::Relaxed);
    }
}
