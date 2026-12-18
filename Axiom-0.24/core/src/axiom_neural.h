// Axiom experimental evaluation, GPL-3.0-or-later.
#pragma once
#include <array>
#include <fstream>
#include <cmath>
#include <algorithm>
#include "position.h"
namespace Stockfish::Axiom {
struct Net {
 std::array<float, 768*32+32+32+1> w{};
 bool valid=false;
 Net(){ std::ifstream f("axiom-neural.txt"); std::string magic; if(!(f>>magic)||magic!="AXIOM32") return; for(auto& x:w) if(!(f>>x)||!std::isfinite(x)||std::abs(x)>1000) return; valid=true; }
 int eval(const Position& p) const {
  if(!valid) return 0;
  std::array<float,32> h{}; for(int j=0;j<32;j++) h[j]=w[24576+j];
  for(int s=0;s<64;s++){ auto pc=p.piece_on(Square(s)); if(pc==NO_PIECE) continue; int k=(color_of(pc)==WHITE?0:6)+int(type_of(pc))-1; for(int j=0;j<32;j++) h[j]+=w[(k*64+s)*32+j]; }
  float v=w.back(); for(int j=0;j<32;j++) v+=std::clamp(h[j],0.f,1.f)*w[24608+j];
  return int(std::clamp(v,-500.f,500.f))*(p.side_to_move()==WHITE?1:-1);
 }
};
inline const Net net{};
inline int pressure(const Position& p){ int v=0; for(Color c:{WHITE,BLACK}){ auto b=p.pieces(c,PAWN); int n=0; while(b){ auto s=pop_lsb(b); int r=int(rank_of(s)); if(c==BLACK)r=7-r; n+=std::max(0,r-2)*3; } v+=(c==p.side_to_move()?n:-n); } return v; }
}
