use std::io;

fn main (){
    println! ("Konversi Temeperatur");
    println!("1: Celcius ke Farenheit");
    println!("2: Farenheit ke Celcius");
    println!("pilih salah satu opsi (1 atau 2):");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Gagal ngebaca input nih");
    
    let choice: u32 = match choice.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("Pilihannya salah bro.enter 1 atau 2.");
            return;
        }
    };

    if choice == 1 {
        celcius_to_fahrenheit();
    }else if choice == 2{
        farenheit_to_celcius();
    }else{
        println!("pilihannya salah bro.enter 1 atau 2")
    }
}

fn celcius_to_fahrenheit(){
    println!("masukan angka celcius nya bro");

    let mut temp = String::new();
    io::stdin().read_line(&mut temp).expect("gagal membaca input nih bro");

    let temp: f64 = match temp.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("input mu salah bro.tolong enter nomor yang benar");
            return;
        }
    };

    let fahrenheit = (temp * 9.0 / 5.0) + 32.0;
    println!("{:.2} C is {:.2} F",temp,fahrenheit);
}

 fn farenheit_to_celcius (){
    println!("masukan angka fahrenheitnya bro");

    let mut temp = String::new();
    io::stdin().read_line(&mut temp).expect("gagal membaca input nih bro");

    let temp: f64 = match temp.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("input mu salah bro.tolong enter nomor yang benar");
            return
        }
    };

    let celcius = (temp - 32.0) * 5.0/9.0;
    println!("{:.2} F is {:.2} C",temp,celcius);
 }