use nes_emulator::cpu::CPU;

fn main() {
    // Example usage
    let mut cpu = CPU::new();
    cpu.interpret(vec![0xa9, 0x05, 0x00]);
    println!("Register A: {}", cpu.register_a);
}