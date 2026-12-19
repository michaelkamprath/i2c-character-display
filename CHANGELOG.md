# `i2c-character-display` Change Log

## [Unreleased]
* Documentation: synced the README with the library docs, corrected the example dependency version, and fixed typos throughout the docs.
* Fixed an off-by-one error in the ST7032i `write_bytes` implementation that could panic when writing more than 81 bytes of data. It now returns `CharacterDisplayError::BufferTooSmall` as intended.
* Added datasheet timing delays to the HD44780 adapter initialization sequence: a 40 ms power-on wait, 42 us after each normal instruction, and 1.53 ms after clear display and return home. Previously these instructions were sent back to back with no execution-time delays, which could drop instructions on faster I2C buses.
* On displays with multiple HD44780 controllers, `home()` now homes all controllers instead of only the first one.
* On displays with multiple HD44780 controllers, the cursor and blink state is now tracked as a single logical state: the cursor follows the active controller when the controller changes, and at most one controller shows a cursor at a time.
## [0.6.0] - TBD
* **Breaking**: Removed deprecated `CharacterDisplayError::UnsupportedOperation` variant. Use `CharacterDisplayError::UnsupportedOperationWithMessage` instead.
* Fixed clippy warnings for doc comment indentation.
* Fixed CHANGELOG GitHub comparison links to point to correct repository.
## [0.5.2] - 2026-08-24
* `CharacterDisplayError` now implements `Debug`, `Clone`, `Copy`, and `PartialEq` based on the I2C peripheral's associated error type rather than on the peripheral type itself. This allows the error to be used with shared-bus wrappers such as `embedded_hal_bus::i2c::AtomicDevice`, which do not implement those traits. Thanks to @ede1998 for the report and fix.
## [0.5.1] - 2025-10-18
* Fixed several bugs and improved documentation.

## [0.5.0] - 2025-02-16
* Refactored code base to make it easier to add support for new character display controllers which minimal duplication of code.
* Added support for the ST7032i controller

## [0.4.0] - 2024-11-24
* Completely refactored code to enable different controller types.
* Improved error handling and test coverage.
* Added support for character displays using the AIP31068L controller, which has I2C support built in.

## [0.3.0] - 2024-11-03
* Added support for data reads from the LCD Character Display for I2C adapters that support it. Refactored code to support this.
* Improved documentation

## [0.2.1] - 2024-10-26
* Added support for `ufmt`
* Added `display_type()` method to `BaseCharacterDisplay` to allow for querying the display type
* Improved documentation

## [0.2.0]  - 2024-10-19
* Added support for 40x4 character displays using two HD44780 controllers with a PCF8574T I2C adapter wired with two enable pins, one for each controller.
* Improved unit tests

## 0.1.0
Initial release. Support for both Generic PCF8574T I2C and Adafruit Backpack character display adapters.

[Unreleased]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.5.2...HEAD
[0.5.2]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/michaelkamprath/i2c-character-display/compare/v0.1.0...v0.2.0
