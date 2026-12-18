"""Generate teacher-labelled FEN/score records with Axiom UCI. Not a NNUE trainer."""
import argparse, json, random, pathlib
import chess, chess.engine
p=argparse.ArgumentParser(); p.add_argument('--engine',default='axiom.exe'); p.add_argument('--games',type=int,default=10); p.add_argument('--nodes',type=int,default=5000); p.add_argument('--seed',type=int,default=22); p.add_argument('--output',default='selflearning/dataset/teacher.jsonl'); a=p.parse_args()
r=random.Random(a.seed); out=pathlib.Path(a.output); out.parent.mkdir(parents=True,exist_ok=True)
with chess.engine.SimpleEngine.popen_uci(str(pathlib.Path(a.engine).resolve())) as e, out.open('a',encoding='utf8') as f:
 e.configure({'Threads':1,'Hash':128,'UCI_LimitStrength':False,'Axiom Neural':pathlib.Path('axiom-neural.txt').exists(),'Axiom Pressure':True,'Axiom Deep Search':True})
 for game in range(a.games):
  b=chess.Board(); rows=[]
  for _ in range(8):
   if b.is_game_over(): break
   b.push(r.choice(list(b.legal_moves)))
  for ply in range(240):
   if b.is_game_over(claim_draw=True): break
   info=e.analyse(b,chess.engine.Limit(nodes=a.nodes)); pv=info.get('pv',[])
   if not pv: break
   rows.append({'fen':b.fen(),'score_white_cp':info['score'].white().score(mate_score=100000),'bestmove':pv[0].uci()}); b.push(pv[0])
  result=b.result(claim_draw=True)
  for row in rows: f.write(json.dumps(dict(row,result=result))+'\n')
  f.flush(); print(game+1,result,len(rows),flush=True)
