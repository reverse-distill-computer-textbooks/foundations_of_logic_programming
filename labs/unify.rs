use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq,Eq)]
enum Term { V(u8), F(char, Vec<Term>) }
use Term::{V,F};
fn apply(t:&Term,e:&BTreeMap<u8,Term>)->Term {
    match t { V(x)=>e.get(x).map_or_else(||t.clone(),|u|apply(u,e)),
        F(f,xs)=>F(*f,xs.iter().map(|x|apply(x,e)).collect()) }
}
fn occurs(x:u8,t:&Term)->bool {
    match t { V(y)=>x==*y, F(_,xs)=>xs.iter().any(|y|occurs(x,y)) }
}
fn unify(mut pending:Vec<(Term,Term)>)->Option<BTreeMap<u8,Term>> {
    let mut e=BTreeMap::new();
    while let Some((a,b))=pending.pop() {
        let (a,b)=(apply(&a,&e),apply(&b,&e));
        if a==b {continue}
        match (a,b) {
            (V(x),t)|(t,V(x))=>{ if occurs(x,&t) {return None} e.insert(x,t); }
            (F(f,xs),F(g,ys)) if f==g && xs.len()==ys.len()=>pending.extend(xs.into_iter().zip(ys)),
            _=>return None
        }
    }
    Some(e)
}
fn f(t:Term)->Term { F('f',vec![t]) }
fn main() { println!("finite cycle rejected: {}",unify(vec![(V(0),f(V(1))),(V(1),V(0))]).is_none()); }
#[test]
fn bounded_oracle() {
    let (a,b)=(F('a',vec![]),F('b',vec![]));
    let terms=[V(0),V(1),a.clone(),b.clone(),f(V(0)),f(V(1)),f(a.clone()),f(b.clone())];
    let ground=[a.clone(),b.clone(),f(a.clone()),f(b.clone()),f(f(a)),f(f(b))];
    assert!(unify(vec![(V(0),f(V(1))),(V(1),V(0))]).is_none());
    for l in &terms { for r in &terms {
        let ans=unify(vec![(l.clone(),r.clone())]);
        let oracle=ground.iter().any(|x|ground.iter().any(|y|{
            let e=BTreeMap::from([(0,x.clone()),(1,y.clone())]);
            apply(l,&e)==apply(r,&e)
        }));
        assert_eq!(ans.is_some(),oracle);
        if let Some(e)=ans {assert_eq!(apply(l,&e),apply(r,&e));}
    }}
}
