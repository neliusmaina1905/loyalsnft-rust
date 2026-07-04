#[derive(Debug,Clone,PartialEq,Eq)] pub struct TxReference{pub hash:String,pub block:u64,pub log_index:u32}
impl TxReference{pub fn key(&self)->String{format!("{}:{}:{}",self.hash,self.block,self.log_index)} pub fn is_plausible(&self)->bool{self.hash.len()>=16 && self.block>0}}
