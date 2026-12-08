//! Register-level scaffolding only; not cycle-accurate hardware.
#[derive(Debug,Clone,Copy,Default)]pub struct Timer{pub counter:u32,pub compare:u32,pub enabled:bool,pub interrupt_pending:bool}
impl Timer{pub fn tick(&mut self,cycles:u32){if !self.enabled{return}let old=self.counter;self.counter=self.counter.wrapping_add(cycles);if self.compare!=0&&(self.counter>=self.compare||self.counter<old){self.interrupt_pending=true}}pub fn acknowledge(&mut self){self.interrupt_pending=false}}
#[derive(Debug,Clone,Copy,Default)]pub struct InterruptController{pub status:u32,pub mask:u32}
impl InterruptController{pub fn raise(&mut self,line:u8){if line<32{self.status|=1u32<<line}}pub fn clear(&mut self,bits:u32){self.status&=!bits}pub fn pending(&self)->u32{self.status&self.mask}}
#[derive(Debug,Clone,Copy,Default)]pub struct DmaChannel{pub madr:u32,pub qwc:u32,pub chcr:u32,pub active:bool}
impl DmaChannel{pub fn start(&mut self,address:u32,quadwords:u32,control:u32){self.madr=address;self.qwc=quadwords;self.chcr=control;self.active=true}pub fn complete(&mut self){self.active=false;self.qwc=0;self.chcr&=!(1<<8)}}
#[derive(Debug,Default)]pub struct DmaController{pub vif0:DmaChannel,pub vif1:DmaChannel,pub gif:DmaChannel,pub sif0:DmaChannel,pub sif1:DmaChannel,pub sif2:DmaChannel,pub spr:DmaChannel,pub ipu:DmaChannel}
#[cfg(test)]mod tests{use super::*;#[test]fn timer_interrupt(){let mut t=Timer{counter:0,compare:10,enabled:true,interrupt_pending:false};t.tick(10);assert!(t.interrupt_pending)}#[test]fn interrupt_mask(){let mut i=InterruptController::default();i.raise(2);i.mask=1<<2;assert_eq!(i.pending(),4);i.clear(4);assert_eq!(i.pending(),0)}#[test]fn dma_complete(){let mut d=DmaChannel::default();d.start(0x1000,4,1<<8);d.complete();assert!(!d.active);assert_eq!(d.qwc,0)}}
