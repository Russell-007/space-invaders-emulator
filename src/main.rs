struct CPU {
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    a: u8,
    pc: u16,
    sp: u16,
    sign: bool,
    zero: bool,
    aux_carry: bool,
    parity: bool,
    carry: bool,
}

struct Bus {
    memory: [u8; 16384],
}

impl CPU {
    fn new() -> Self {
        CPU {
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            a: 0,
            pc: 0,
            sp: 0,
            sign: false,
            zero: false,
            aux_carry: false,
            parity: false,
            carry: false,
        }
    }
    fn step(&mut self, bus: &mut Bus) {
        // 1. fetch — read one byte at PC
        let opcode = bus.read(self.pc);
        // 2. advance PC
        self.pc += 1;
        
        // 3. decode and execute
        match opcode {
            0x00 =>{
                // NOP
                return;
            }
            0x06 => {
                // MVI B, byte
                self.b = bus.read(self.pc);
                self.pc += 1;
            }
            0x11 =>{
                // LXI D, addr — load 16-bit value into DE
                let lo = bus.read(self.pc) as u16;
                let hi = bus.read(self.pc + 1) as u16;
                self.pc += 2;
                self.b = hi as u8;
                self.c = lo as u8;
            }

            0x31 => {
                // LXI SP, addr — load 16-bit value into SP
                let lo = bus.read(self.pc) as u16;
                let hi = bus.read(self.pc + 1) as u16;
                self.pc += 2;
                self.sp = hi << 8 | lo;
            }
            0xC3 => {
                // JMP addr
                let low = bus.read(self.pc) as u16;
                let high = bus.read(self.pc + 1) as u16;
                self.pc += 2;
                let addr = (high << 8) | low;
                self.pc = addr;
            }
            0xC9 => {
                // RET
                let low = bus.read(self.sp) as u16;
                let high = bus.read(self.sp + 1) as u16;
                self.sp += 2;
                self.pc = (high <<8) | low;
            }
            0xCD => {
                // read the target address (3 byte instruction)
                let lo = bus.read(self.pc) as u16;
                let hi = bus.read(self.pc + 1) as u16;
                self.pc += 2;
                let addr = (hi << 8) | lo;

                // push return address (current PC) onto stack
                bus.write(self.sp - 1, (self.pc >> 8) as u8);  // high byte
                bus.write(self.sp - 2, (self.pc & 0xFF) as u8); // low byte
                self.sp -= 2;

                // jump to called address
                self.pc = addr;
            }
            _ => println!("unknown opcode: {:#04X}", opcode),
        }
    }
}

impl Bus {
    fn new() -> Self {
        Bus {
            memory: [0; 16384],
        }
    }
    fn read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }
    fn write(&mut self, addr: u16, value: u8) {
        self.memory[addr as usize] = value;
    }

    fn load_rom(&mut self, data: &[u8]){
        for (i, &bytes) in data.iter().enumerate() {
            self.memory[i] = bytes;
        }
    }
}

fn main() {
    let mut cpu = CPU::new();
    let mut bus = Bus::new();

    let rom = std::fs::read("roms/invaders.rom").expect("could not read rom");
    bus.load_rom(&rom);

    for _ in 0..10 {
        cpu.step(&mut bus);
    }
}
