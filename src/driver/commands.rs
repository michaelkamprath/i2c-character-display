//! HD44780-compatible instruction and flag values.
//!
//! These are the single source of truth for the command set shared by the
//! HD44780, AiP31068 and ST7032i drivers. Values follow the HD44780
//! datasheet; the AiP31068 and ST7032i use a similar command set with
//! controller-specific additions defined in their own modules.

// commands
/// Clear display, set cursor position to zero
pub const LCD_CMD_CLEARDISPLAY: u8 = 0x01;
/// Set cursor position to zero
pub const LCD_CMD_RETURNHOME: u8 = 0x02;
/// Sets the entry mode
pub const LCD_CMD_ENTRYMODESET: u8 = 0x04;
/// Controls the display; does stuff like turning it off and on
pub const LCD_CMD_DISPLAYCONTROL: u8 = 0x08;
/// Lets you move the cursor
pub const LCD_CMD_CURSORSHIFT: u8 = 0x10;
/// Used to send the function to set to the display
pub const LCD_CMD_FUNCTIONSET: u8 = 0x20;
/// Used to set the CGRAM (character generator RAM) with characters
pub const LCD_CMD_SETCGRAMADDR: u8 = 0x40;
/// Used to set the DDRAM (Display Data RAM)
pub const LCD_CMD_SETDDRAMADDR: u8 = 0x80;

// flags for display entry mode
/// Used to set text to flow from left to right
pub const LCD_FLAG_ENTRYLEFT: u8 = 0x02;
/// Used to 'right justify' text from the cursor
pub const LCD_FLAG_ENTRYSHIFTINCREMENT: u8 = 0x01;
/// Used to 'left justify' text from the cursor
pub const LCD_FLAG_ENTRYSHIFTDECREMENT: u8 = 0x00;

// flags for display on/off control
/// Turns the display on
pub const LCD_FLAG_DISPLAYON: u8 = 0x04;
/// Turns the cursor on
pub const LCD_FLAG_CURSORON: u8 = 0x02;
/// Turns the cursor off
pub const LCD_FLAG_CURSOROFF: u8 = 0x00;
/// Turns on the blinking cursor
pub const LCD_FLAG_BLINKON: u8 = 0x01;
/// Turns off the blinking cursor
pub const LCD_FLAG_BLINKOFF: u8 = 0x00;

// flags for display/cursor shift
/// Flag for moving the display
pub const LCD_FLAG_DISPLAYMOVE: u8 = 0x08;
/// Flag for moving right
pub const LCD_FLAG_MOVERIGHT: u8 = 0x04;
/// Flag for moving left
pub const LCD_FLAG_MOVELEFT: u8 = 0x00;

// flags for function set
/// LCD 8 bit mode
pub const LCD_FLAG_8BITMODE: u8 = 0x10;
/// LCD 4 bit mode
pub const LCD_FLAG_4BITMODE: u8 = 0x00;
/// LCD 2 line mode
pub const LCD_FLAG_2LINE: u8 = 0x08;
/// 8 pixel high font mode
pub const LCD_FLAG_5X8_DOTS: u8 = 0x00;
