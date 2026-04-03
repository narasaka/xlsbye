# xlsbye

Convert `.xlsb` files to `.xlsx` or `.xlsm`.

## Install

Install from Git:

```bash
cargo install --git https://github.com/narasaka/xlsbye.git xlsbye-cli
```

Or build it locally:

```bash
cargo build --release
```

Or install from the local checkout:

```bash
cargo install --path crates/xlsbye-cli
```

After that, use the command as:

```bash
xlsbye
```

## Usage

Basic command:

```bash
xlsbye input.xlsb -o output.xlsx
```

Convert `.xlsb` to `.xlsm`:

```bash
xlsbye input.xlsb -o output.xlsm
```

Convert `.xlsb` to `.xlsx`:

```bash
xlsbye input.xlsb -o output.xlsx
```

Example:

```bash
xlsbye /home/narasaka/testfiles/xlsb_input.xlsb -o /home/narasaka/testfiles/xlsbye_converted_v6.xlsm
```

```bash
xlsbye /home/narasaka/testfiles/xlsb_input.xlsb -o /home/narasaka/testfiles/xlsbye_converted_v6.xlsx
```

If you omit `-o`, `xlsbye` will create an output file next to the input and choose the extension automatically.

Verbose logging:

```bash
xlsbye --verbose input.xlsb -o output.xlsx
```
