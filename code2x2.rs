
use array2::Array2;
use std::io::{self, Write};
use bitpack::news;
use bitpack::newu;
use bitpack::gets;
use bitpack::getu;
//use std::fs::File;

pub fn process_blocks(img: &Array2<[f32; 3]>) {
    let height = img.height();
    let width = img.width();

    let mut codewords: Vec<u32> = Vec::new();


    // Loop over blocks in steps of 2 (row-major order)
    for row in (0..height).step_by(2) {
        for col in (0..width).step_by(2) {

            let px0 = img.get(row, col).unwrap();
            let px1 = img.get(row, col + 1).unwrap();
            let px2 = img.get(row + 1, col).unwrap();
            let px3 = img.get(row + 1, col + 1).unwrap();

            //y,pb,pr values 
            let y_vals = [px0[0], px1[0], px2[0], px3[0]];
            let pb_vals = [px0[1], px1[1], px2[1], px3[1]];
            let pr_vals = [px0[2], px1[2], px2[2], px3[2]];

            //pb,pr averages
            let pb_avg = (pb_vals.iter().sum::<f32>()) / 4.0;
            let pr_avg = (pr_vals.iter().sum::<f32>()) / 4.0; 

            //pb,pr index_of_chroma
            let pb_index = csc411_arith::index_of_chroma(pb_avg);
            let pr_index = csc411_arith::index_of_chroma(pr_avg);

            //dct to y / a is quantized 
            let (a_q, b, c, d) = compute_dct(y_vals);

            //qantize c,b,d
            let (b_q, c_q, d_q) = quantize_bcd(b, c, d);

            let word = pack_codeword(a_q, b_q.into(), c_q.into(), d_q.into(), pb_index, pr_index);

            codewords.push(word);

        }
    }

     println!("Compressed image format 2\n{} {}", width, height);
    // Write all codewords in big-endian order
    for &word in &codewords {
        io::stdout().write_all(&word.to_be_bytes()).unwrap();
    }
// Open file for writing
  //  let mut file = File::create("compressed.img").expect("faliled");

    // Write header as UTF-8 text
  //  writeln!(file, "Compressed image format 2\n{} {}", width, height).expect("failed 2");

    // Write codewords in big-endian binary format
  //  for &word in &codewords {
  //      file.write_all(&word.to_be_bytes()).expect("failed 3");
  //  }

}

pub fn unpack_codeword(word: u32)-> (f32, f32, f32, f32, usize, usize){

    let a_int = gets(word as u64, 9, 23).unwrap() as f32 / 511.0;
    let b = gets(word as u64, 5, 18).unwrap() as f32 / 50.0;
    let c = gets(word as u64, 5, 13).unwrap() as f32 / 50.0;
    let d = gets(word as u64, 5, 8).unwrap() as f32 / 50.0;
    let pb_index = getu(word as u64, 4, 4).unwrap() as usize;
    let pr_index = getu(word as u64, 4, 0).unwrap() as usize;

    (a_int, b, c, d, pb_index, pr_index)
}


fn compute_dct(vals: [f32; 4])-> (u16, f32, f32, f32){

    let a =(vals[3] +vals[2]+vals[1]+vals[0])/4.0;
    let b =(vals[3] +vals[2] -vals[1]- vals[0])/4.0;
    let c =(vals[3]  -vals[2] +vals[1] -vals[0])/4.0;
    let d =(vals[3] -vals[2] -vals[1]+vals[0])/4.0;

    let a_q = (a * 511.0).round().clamp(0.0, 511.0) as u16;


    (a_q ,b,c,d)

}

fn quantize_bcd(b: f32, c: f32, d: f32) -> (i8, i8, i8) {

   fn quantize(val: f32) -> i8{
        let clamped = val.clamp(-0.3, 0.3);
        let scaled = (clamped * 50.0).round(); 
        scaled.clamp(-15.0, 15.0) as i8
   }
    
    (quantize(b), quantize(c), quantize(d))
}

fn pack_codeword(a: u16, b: i32, c: i32, d: i32, pb: usize, pr: usize) -> u32 {
    
    let b_int = b as i64;
    let c_int = c as i64;
    let d_int = d as i64;
    let pb_int = pb as u64;
    let pr_int = pr as u64;

    let mut word: u64 = 0;

// |---a (9)---|--b (5)--|--c (5)--|--d (5)--|--pb(4)--|--pr(4)--|

    word = newu(word, 9, 23, a.into()).unwrap();
    word = news(word, 5, 18, b_int).unwrap();
    word = news(word, 5, 13, c_int).unwrap();
    word = news(word, 5, 8, d_int).unwrap();
    word = newu(word, 4, 4, pb_int).unwrap();
    word = newu(word, 4, 0, pr_int).unwrap();

    word as u32
}





