//! Early EE interpreter subset; not full MIPS III, MMI, COP0 or COP1.
use ps2_memory::{MemoryError,MemoryRegion};
use std::fmt;
#[derive(Debug,Clone,PartialEq,Eq)] pub enum EeError{Memory(MemoryError),Unsupported{pc:u32,instruction:u32}}
impl From<MemoryError> for EeError{fn from(e:MemoryError)->Self{Self::Memory(e)}}
impl fmt::Display for EeError{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{match self{Self::Memory(e)=>write!(f,"{e}"),Self::Unsupported{pc,instruction}=>write!(f,"unsupported EE instruction {instruction:#010x} at {pc:#010x}")}}}
impl std::error::Error for EeError{}
#[derive(Debug,Clone)] pub struct EeCpu{pub gpr:[u64;32],pub hi:u64,pub lo:u64,pub pc:u32,pub cop0:[u32;32],pub fpr:[u64;32]}
impl Default for EeCpu{fn default()->Self{Self{gpr:[0;32],hi:0,lo:0,pc:0xbfc00000,cop0:[0;32],fpr:[0;32]}}}
impl EeCpu{
 pub fn step(&mut self,ram:&mut MemoryRegion)->Result<(),EeError>{let pc=self.pc;let ins=ram.read_u32(pc)?;self.pc=self.pc.wrapping_add(4);let op=ins>>26;let rs=((ins>>21)&31)as usize;let rt=((ins>>16)&31)as usize;let rd=((ins>>11)&31)as usize;let imm=ins as u16 as i16 as i64 as u64;match op{0=>match ins&63{0=>{},0x21=>self.write(rd,self.gpr[rs].wrapping_add(self.gpr[rt])),0x23=>self.write(rd,self.gpr[rs].wrapping_sub(self.gpr[rt])),_=>return Err(EeError::Unsupported{pc,instruction:ins})},9=>self.write(rt,self.gpr[rs].wrapping_add(imm)),0x0d=>self.write(rt,self.gpr[rs]|ins as u16 as u64),0x0f=>self.write(rt,(ins as u16 as u64)<<16),_=>return Err(EeError::Unsupported{pc,instruction:ins})}self.gpr[0]=0;Ok(())}
 fn write(&mut self,i:usize,v:u64){if i!=0{self.gpr[i]=v}}
}
#[cfg(test)]mod tests{use super::*;#[test]fn addiu_and_zero_reg(){let mut m=MemoryRegion::new(16);m.write_u32(0,(9<<26)|7).unwrap();let mut c=EeCpu{pc:0,..EeCpu::default()};c.step(&mut m).unwrap();assert_eq!(c.gpr[0],0);assert_eq!(c.pc,4);}}
