#![no_std]
#![no_main]

use cortex_m::delay;
use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{adc, pac, prelude::*, rcc::Config, time::Hertz};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Access GPIO as Analog Input Single Conversion DMA");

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

    // Create a delay instance using the Cortex-M3 System Timer (SYST)
    let mut delay = delay::Delay::new(cp.SYST, clocks.clocks.hclk().to_Hz());

    // Initialize ADC1 peripheral
    let adc1 = adc::Adc::new(dp.ADC1, &mut clocks);

    // Configure GPIO PA0 as Analog Input
    let mut gpioa = dp.GPIOA.split(&mut clocks);
    let potentio = gpioa.pa0.into_analog(&mut gpioa.crl);

    // Initialize DMA1
    let dma1_channels = dp.DMA1.split(&mut clocks);

    // Link ADC with DMA Channel 1
    let mut adc_dma = adc1.with_dma(potentio, dma1_channels.1);

    // Prepare Buffer to be filled by DMA
    // (Example: taking 10 samples for averaging)
    let mut buffer = cortex_m::singleton!(: [u16; 10] = [0; 10]).unwrap();

    loop {
        // CPU commands ADC to convert and use DMA to store data in the buffer
        let transfer = adc_dma.read(buffer);

        // Read conversion results from the DMA buffer
        let (recovered_buffer, recovered_adc_dma) = transfer.wait();

        // Process data (average 10 samples) and calculate voltage
        // from the digital values read
        let sum: u32 = recovered_buffer.iter().map(|&v| v as u32).sum();
        let avg = (sum / recovered_buffer.len() as u32) as u16;
        let voltage = (avg as f32 / 4095.0) * 3.3;

        // Send message to PC/laptop
        defmt::println!("Raw Avg: {} | Volt: {}V", avg, voltage);

        // Return buffer and adc variables to be reused in the next loop iteration
        adc_dma = recovered_adc_dma;
        buffer = recovered_buffer;

        // Wait for 200ms
        delay.delay_ms(200);
    }
}
