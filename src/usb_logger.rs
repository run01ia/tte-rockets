use core::fmt;
use usb_device::{bus::UsbBusAllocator, prelude::*};
use usbd_serial::{SerialPort, USB_CLASS_CDC};

pub struct UsbLogger<'a, B: usb_device::bus::UsbBus> {
    serial: SerialPort<'a, B>,
    usb_dev: UsbDevice<'a, B>,
}

impl<'a, B: usb_device::bus::UsbBus> UsbLogger<'a, B> {
    pub fn new(usb_bus: &'a UsbBusAllocator<B>) -> Self {
        let serial = SerialPort::new(usb_bus);
        let usb_dev = UsbDeviceBuilder::new(usb_bus, UsbVidPid(0x16c0, 0x27dd))
            .device_class(USB_CLASS_CDC)
            .build();

        Self { serial, usb_dev }
    }

    pub fn log(&mut self, msg: &str) {
        // pollingが必要らしい。
        let _ = self.usb_dev.poll(&mut [&mut self.serial]);
        let _ = self.serial.write(msg.as_bytes());
    }
}

// core::fmt::Write
impl<'a, B: usb_device::bus::UsbBus> fmt::Write for UsbLogger<'a, B> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.log(s);
        Ok(())
    }
}
