use crate::{
    driver::{
        commands::{
            LCD_CMD_CLEARDISPLAY, LCD_CMD_CURSORSHIFT, LCD_CMD_DISPLAYCONTROL,
            LCD_CMD_ENTRYMODESET, LCD_CMD_RETURNHOME, LCD_CMD_SETCGRAMADDR, LCD_CMD_SETDDRAMADDR,
            LCD_FLAG_BLINKON, LCD_FLAG_CURSORON, LCD_FLAG_DISPLAYMOVE, LCD_FLAG_DISPLAYON,
            LCD_FLAG_ENTRYLEFT, LCD_FLAG_ENTRYSHIFTINCREMENT, LCD_FLAG_MOVELEFT,
            LCD_FLAG_MOVERIGHT,
        },
        DeviceHardwareTrait, DisplayActionsTrait,
    },
    CharacterDisplayError,
};
use embedded_hal::{delay::DelayNs, i2c};

/// `StandardActionsHandler`` is a struct that implements the `DisplayActionsTrait` trait. Most of the
/// character displays use a standard set of commands to control the display. This struct implements
/// for those standard commands.
#[derive(Default)]
pub struct StandardCharacterDisplayHandler {
    display_function: u8,
    display_control: u8,
    display_mode: u8,
}

impl StandardCharacterDisplayHandler {
    pub fn get_display_function(&self) -> u8 {
        self.display_function
    }

    pub fn get_display_control(&self) -> u8 {
        self.display_control
    }

    pub fn get_display_mode(&self) -> u8 {
        self.display_mode
    }
}
impl<I2C, DELAY, DEVICE> DisplayActionsTrait<I2C, DELAY, DEVICE> for StandardCharacterDisplayHandler
where
    I2C: i2c::I2c,
    DELAY: DelayNs,
    DEVICE: DeviceHardwareTrait<I2C, DELAY>,
{
    fn init_display_state(
        &mut self,
        display_function: u8,
        display_control: u8,
        display_mode: u8,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        self.display_function = display_function;
        self.display_control = display_control;
        self.display_mode = display_mode;
        Ok(())
    }

    fn clear(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(false, &[LCD_CMD_CLEARDISPLAY])?;
        // wait for command to complete
        device.delay().delay_us(1530);
        Ok(())
    }

    fn home(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(false, &[LCD_CMD_RETURNHOME])?;
        // wait for command to complete
        device.delay().delay_us(1530);
        Ok(())
    }

    fn set_cursor(
        &mut self,
        device: &mut DEVICE,
        col: u8,
        row: u8,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        if row >= device.lcd_type().rows() {
            return Err(CharacterDisplayError::RowOutOfRange);
        }
        if col >= device.lcd_type().cols() {
            return Err(CharacterDisplayError::ColumnOutOfRange);
        }

        device.write_bytes(
            false,
            &[LCD_CMD_SETDDRAMADDR | (col + device.lcd_type().row_offsets()[row as usize])],
        )?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn show_cursor(
        &mut self,
        device: &mut DEVICE,
        show_cursor: bool,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        if show_cursor {
            self.display_control |= LCD_FLAG_CURSORON;
        } else {
            self.display_control &= !LCD_FLAG_CURSORON;
        }
        device.write_bytes(false, &[LCD_CMD_DISPLAYCONTROL | self.display_control])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn blink_cursor(
        &mut self,
        device: &mut DEVICE,
        blink_cursor: bool,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        if blink_cursor {
            self.display_control |= LCD_FLAG_BLINKON;
        } else {
            self.display_control &= !LCD_FLAG_BLINKON;
        }
        device.write_bytes(false, &[LCD_CMD_DISPLAYCONTROL | self.display_control])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn show_display(
        &mut self,
        device: &mut DEVICE,
        show_display: bool,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        if show_display {
            self.display_control |= LCD_FLAG_DISPLAYON;
        } else {
            self.display_control &= !LCD_FLAG_DISPLAYON;
        }
        device.write_bytes(false, &[LCD_CMD_DISPLAYCONTROL | self.display_control])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn scroll_left(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(
            false,
            &[LCD_CMD_CURSORSHIFT | LCD_FLAG_DISPLAYMOVE | LCD_FLAG_MOVELEFT],
        )?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn scroll_right(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(
            false,
            &[LCD_CMD_CURSORSHIFT | LCD_FLAG_DISPLAYMOVE | LCD_FLAG_MOVERIGHT],
        )?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn left_to_right(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        self.display_mode |= LCD_FLAG_ENTRYLEFT;
        device.write_bytes(false, &[LCD_CMD_ENTRYMODESET | self.display_mode])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn right_to_left(&mut self, device: &mut DEVICE) -> Result<(), CharacterDisplayError<I2C>> {
        self.display_mode &= !LCD_FLAG_ENTRYLEFT;
        device.write_bytes(false, &[LCD_CMD_ENTRYMODESET | self.display_mode])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn autoscroll(
        &mut self,
        device: &mut DEVICE,
        autoscroll: bool,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        if autoscroll {
            self.display_mode |= LCD_FLAG_ENTRYSHIFTINCREMENT;
        } else {
            self.display_mode &= !LCD_FLAG_ENTRYSHIFTINCREMENT;
        }
        device.write_bytes(false, &[LCD_CMD_ENTRYMODESET | self.display_mode])?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    fn print(&mut self, device: &mut DEVICE, text: &str) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(true, text.as_bytes())?;
        // wait for command to complete
        device.delay().delay_us(43);
        Ok(())
    }

    fn backlight(
        &mut self,
        _device: &mut DEVICE,
        _on: bool,
    ) -> Result<(), CharacterDisplayError<I2C>> {
        #[cfg(feature = "defmt")]
        defmt::warn!("Backlight control not supported on this display");
        Err(CharacterDisplayError::UnsupportedOperationWithMessage(
            "backlight",
        ))
    }

    fn create_char(
        &mut self,
        device: &mut DEVICE,
        location: u8,
        charmap: [u8; 8],
    ) -> Result<(), CharacterDisplayError<I2C>> {
        device.write_bytes(false, &[LCD_CMD_SETCGRAMADDR | ((location & 0x7) << 3)])?;
        device.write_bytes(true, &charmap)?;
        // wait for command to complete
        device.delay().delay_us(39);
        Ok(())
    }

    /// Read the device data into the buffer.
    /// This function is not supported by the AIP31068 driver.
    fn read_device_data(
        &self,
        _device: &mut DEVICE,
        _buffer: &mut [u8],
    ) -> Result<(), CharacterDisplayError<I2C>> {
        Err(CharacterDisplayError::UnsupportedOperationWithMessage(
            "read_device_data",
        ))
    }

    /// Read the address counter.
    /// This function is not supported by the AIP31068 driver.
    fn read_address_counter(
        &mut self,
        _device: &mut DEVICE,
    ) -> Result<u8, CharacterDisplayError<I2C>> {
        Err(CharacterDisplayError::UnsupportedOperationWithMessage(
            "read_address_counter",
        ))
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{
        driver::{aip31068::AIP31068, DeviceHardwareTrait},
        DeviceSetupConfig, LcdDisplayType,
    };
    use embedded_hal_mock::eh1::{
        delay::NoopDelay,
        i2c::{Mock as I2cMock, Transaction as I2cTransaction},
    };

    #[test]
    fn test_right_to_left_clears_left_flag() {
        let i2c_address = 0x3e_u8;
        let expected_i2c_transactions = std::vec![
            // left_to_right -> command 0x06
            I2cTransaction::write(i2c_address, std::vec![0b0000_0000, 0x06]),
            // right_to_left -> command 0x04
            I2cTransaction::write(i2c_address, std::vec![0b0000_0000, 0x04]),
        ];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: i2c_address,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        actions.left_to_right(&mut device).unwrap();
        actions.right_to_left(&mut device).unwrap();

        device.i2c().done();
    }

    #[test]
    fn test_home_sends_return_home() {
        let expected_i2c_transactions = std::vec![
            // RETURNHOME = 0x02 with a command control byte
            I2cTransaction::write(0x3e, std::vec![0x00, 0x02]),
        ];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.home(&mut device).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_set_cursor_sends_ddram_address() {
        // row 1, column 5 on a 16x2 display: SETDDRAMADDR | (5 + 0x40) = 0xC5
        let expected_i2c_transactions =
            std::vec![I2cTransaction::write(0x3e, std::vec![0x00, 0xC5]),];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.set_cursor(&mut device, 5, 1).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_set_cursor_out_of_range() {
        let i2c = I2cMock::new(&[]);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        // column 20 is out of range for a 16-column display
        assert!(matches!(
            actions.set_cursor(&mut device, 20, 0),
            Err(CharacterDisplayError::ColumnOutOfRange)
        ));
        // row 2 is out of range for a 2-row display
        assert!(matches!(
            actions.set_cursor(&mut device, 0, 2),
            Err(CharacterDisplayError::RowOutOfRange)
        ));

        device.i2c().done();
    }

    #[test]
    fn test_show_cursor_and_blink_update_display_control() {
        let expected_i2c_transactions = std::vec![
            // show_cursor(true): display_control 0x00 -> 0x02, DISPLAYCONTROL | 0x02 = 0x0A
            I2cTransaction::write(0x3e, std::vec![0x00, 0x0A]),
            // blink_cursor(true): display_control 0x02 -> 0x03, DISPLAYCONTROL | 0x03 = 0x0B
            I2cTransaction::write(0x3e, std::vec![0x00, 0x0B]),
        ];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.show_cursor(&mut device, true).is_ok());
        assert!(actions.blink_cursor(&mut device, true).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_show_display() {
        // show_display(true): display_control 0x00 -> 0x04, DISPLAYCONTROL | 0x04 = 0x0C
        let expected_i2c_transactions =
            std::vec![I2cTransaction::write(0x3e, std::vec![0x00, 0x0C]),];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.show_display(&mut device, true).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_scroll_left_and_right() {
        let expected_i2c_transactions = std::vec![
            // CURSORSHIFT | DISPLAYMOVE | MOVELEFT = 0x18
            I2cTransaction::write(0x3e, std::vec![0x00, 0x18]),
            // CURSORSHIFT | DISPLAYMOVE | MOVERIGHT = 0x1C
            I2cTransaction::write(0x3e, std::vec![0x00, 0x1C]),
        ];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.scroll_left(&mut device).is_ok());
        assert!(actions.scroll_right(&mut device).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_autoscroll() {
        // autoscroll(true): display_mode 0x00 -> 0x01, ENTRYMODESET | 0x01 = 0x05
        let expected_i2c_transactions =
            std::vec![I2cTransaction::write(0x3e, std::vec![0x00, 0x05]),];

        let i2c = I2cMock::new(&expected_i2c_transactions);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(actions.autoscroll(&mut device, true).is_ok());

        device.i2c().done();
    }

    #[test]
    fn test_backlight_unsupported() {
        let i2c = I2cMock::new(&[]);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        assert!(matches!(
            actions.backlight(&mut device, true),
            Err(CharacterDisplayError::UnsupportedOperationWithMessage(_))
        ));

        device.i2c().done();
    }

    #[test]
    fn test_read_unsupported() {
        let i2c = I2cMock::new(&[]);
        let mut device = AIP31068::new(DeviceSetupConfig {
            i2c,
            address: 0x3e,
            lcd_type: LcdDisplayType::Lcd16x2,
            delay: NoopDelay,
        });
        let mut actions = StandardCharacterDisplayHandler::default();

        let mut buffer = [0u8; 1];
        assert!(matches!(
            actions.read_device_data(&mut device, &mut buffer),
            Err(CharacterDisplayError::UnsupportedOperationWithMessage(_))
        ));
        assert!(matches!(
            actions.read_address_counter(&mut device),
            Err(CharacterDisplayError::UnsupportedOperationWithMessage(_))
        ));

        device.i2c().done();
    }
}
