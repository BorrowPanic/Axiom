use chess::{Board, Color, Piece};
const H:usize=16;
const W:&[u8; (768*H+2*H)*2]=include_bytes!("../../models/position.i16");
#[inline] fn weight(i:usize)->i32 {i16::from_le_bytes([W[2*i],W[2*i+1]]) as i32}
/// Integer sparse-input neural residual, white-relative then side-to-move relative.
pub fn residual(b:&Board)->i32 {
 let mut a=[0i32;H]; for j in 0..H {a[j]=weight(768*H+j);}
 for (c,color) in [Color::White,Color::Black].iter().enumerate(){
  for (p,piece) in [Piece::Pawn,Piece::Knight,Piece::Bishop,Piece::Rook,Piece::Queen,Piece::King].iter().enumerate(){
   for sq in *b.pieces(*piece) & *b.color_combined(*color) {
    let offset=(c*384+p*64+sq.to_index())*H;
    for j in 0..H {a[j]+=weight(offset+j);}
   }
  }
 }
 let mut v=0;for j in 0..H {v+=a[j].max(0)*weight(768*H+H+j);}
 if b.side_to_move()==Color::White {v.clamp(-500,500)} else {(-v).clamp(-500,500)}
}
#[cfg(test)] mod tests {use super::*; #[test] fn symmetric_start(){assert_eq!(residual(&Board::default()),0);} #[test] fn positional_signal(){let b:Board="4k3/8/8/8/3N4/8/8/4K3 w - - 0 1".parse().unwrap();let c:Board="4k3/8/8/8/8/8/8/N3K3 w - - 0 1".parse().unwrap();assert!(residual(&b)>residual(&c));}}
