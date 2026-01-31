//This is a program to process comma seperated values in the variable 
//penguin data,originally taken from the Rust in Action book
//the data is abviusly a data from areas of 1st world data
//It can be runned by the command cargo run -q --release
fn main() {
   let penguid_data="\
   common name,length (cm)
   Little penguin,33
   Yellow-eyed penguin,65
   Foirdland penguin , 60
   Invalid,data
   ";
   let records = penguid_data.lines();
   for (i,record)in records.enumerate(){
    if i==0 || record.trim().len()==0{
        continue;
    }
    let fields:Vec<_>=record
    .split(',')
    .map(|feild| feild.trim())
    .collect();
    if cfg!(debug_assertions){
        eprintln!("debug: {:?} -> {:?}",
    record, fields);
    }
    //parsing array fields
    let name=fields[0];
    if let Ok(length)=fields[1].parse::<f32>(){
        println!("{},{}cm",name,length);
    }
   }
}
