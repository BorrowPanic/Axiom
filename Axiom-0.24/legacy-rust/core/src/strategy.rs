use chess::{Board,Color,Piece};
// Tapered evaluation: pawn structure, rook files, king safety and endgame activity.
pub fn residual(b:&Board)->i32 {
 let mut mg=0; let mut eg=0; let mut phase=0;
 for color in [Color::White,Color::Black] {
  let sign=if color==Color::White {1} else {-1};
  let own=*b.color_combined(color); let enemy=*b.color_combined(!color);
  let pawns=*b.pieces(Piece::Pawn)&own; let opp=*b.pieces(Piece::Pawn)&enemy;
  let mut files=[0i32;8]; let mut opposing=[0i32;8];
  for s in pawns {files[s.to_index()%8]+=1;}
  for s in opp {opposing[s.to_index()%8]+=1;}
  let mut m=0; let mut e=0;
  for f in 0..8 {if files[f]>1 {m-=12*(files[f]-1);e-=18*(files[f]-1);} }
  for s in pawns {
   let f=s.to_index()%8; let r=s.to_index()/8; let advance=if color==Color::White {r}else{7-r};
   let lo=f.saturating_sub(1); let hi=(f+1).min(7);
   if (f==0||files[f-1]==0)&&(f==7||files[f+1]==0){m-=12;e-=10;}
   let passed=!opp.into_iter().any(|t|{let tf=t.to_index()%8;let tr=t.to_index()/8;tf>=lo&&tf<=hi&&if color==Color::White {tr>r}else{tr<r}});
   if passed {m+= [0,0,5,12,24,45,80,0][advance];e+=[0,0,10,22,45,80,140,0][advance];}
  }
  for (piece,p) in [(Piece::Knight,1),(Piece::Bishop,1),(Piece::Rook,2),(Piece::Queen,4)] {phase+=p*(*b.pieces(piece)&own).popcnt() as i32;}
  for s in *b.pieces(Piece::Rook)&own {let f=s.to_index()%8;if files[f]==0 {m+=if opposing[f]==0{20}else{10};e+=8;}}
  let k=b.king_square(color).to_index();let f=k%8;let r=k/8;
  let center=(f as i32-3).abs().min((f as i32-4).abs())+(r as i32-3).abs().min((r as i32-4).abs());
  e+=24-8*center;
  let front=if color==Color::White {r.checked_add(1).filter(|&x|x<8)}else{r.checked_sub(1)};
  if let Some(fr)=front {for ff in f.saturating_sub(1)..=(f+1).min(7) {if pawns.into_iter().any(|s|s.to_index()==fr*8+ff){m+=9;}else{m-=7;}}}
  mg+=sign*m;eg+=sign*e;
 }
 let phase=phase.clamp(0,24);let score=(mg*phase+eg*(24-phase))/24;
 if b.side_to_move()==Color::White {score}else{-score}
}
#[cfg(test)] mod tests {use super::*;#[test] fn start_balanced(){assert_eq!(residual(&Board::default()),0);} #[test] fn passed_pawn(){let a:Board="4k3/8/4P3/8/8/8/8/4K3 w - - 0 1".parse().unwrap();let b:Board="4k3/8/8/8/8/8/4P3/4K3 w - - 0 1".parse().unwrap();assert!(residual(&a)>residual(&b));}}
