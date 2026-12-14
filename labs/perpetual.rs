fn prefix(graph:&[(u8,usize)],mut state:usize,n:usize)->String {
    let mut bits=String::new();
    for _ in 0..n {
        let (bit,next)=graph[state];
        bits.push(char::from(b'0'+bit));
        state=next;
    }
    bits
}
fn main() {println!("stream prefix: {}",prefix(&[(0,1),(1,0)],0,10));}
#[test]
fn all_three_state_graphs() {
    for code in 0..216 {
        let graph=[code%6,(code/6)%6,code/36].map(|e|((e/3) as u8,e%3));
        for start in 0..3 {
            for n in 0..13 {
                let oracle:String=(0..n).map(|k|{
                    let pos=(0..k).fold(start,|s,_|graph[s].1);
                    char::from(b'0'+graph[pos].0)
                }).collect();
                assert_eq!(prefix(&graph,start,n),oracle);
                assert!(prefix(&graph,start,n+1).starts_with(&oracle));
            }
        }
    }
}
