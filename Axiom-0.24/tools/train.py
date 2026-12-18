import argparse,json,pathlib,random
import chess,torch
from torch import nn
p=argparse.ArgumentParser();p.add_argument('--device',default='auto');p.add_argument('--epochs',type=int,default=5);p.add_argument('--data',default='selflearning/dataset/teacher.jsonl');a=p.parse_args()
d='cuda' if a.device=='auto' and torch.cuda.is_available() else 'cpu' if a.device=='auto' else a.device
rows={}
for line in pathlib.Path(a.data).read_text().splitlines():
 r=json.loads(line); b=chess.Board(r['fen']); x=torch.zeros(768)
 for sq,pc in b.piece_map().items(): x[((0 if pc.color else 6)+pc.piece_type-1)*64+sq]=1
 y=max(-500,min(500,r['score_white_cp'])); result=r.get('result'); y=.85*y+.15*({'1-0':500,'0-1':-500,'1/2-1/2':0}.get(result,y)); rows[b.board_fen()]=(x,y)
items=list(rows.values()); random.Random(24).shuffle(items)
if len(items)<20: raise SystemExit('Need at least 20 unique positions')
n=max(1,len(items)//10); val=items[:n]; train=items[n:]
m=nn.Sequential(nn.Linear(768,32),nn.Hardtanh(0,1),nn.Linear(32,1)).to(d); opt=torch.optim.AdamW(m.parameters(),lr=.001)
def batch(items): return torch.stack([x for x,y in items]).to(d),torch.tensor([y/500 for x,y in items],device=d).unsqueeze(1)
for epoch in range(a.epochs):
 random.shuffle(train)
 for i in range(0,len(train),256):
  x,y=batch(train[i:i+256]); loss=nn.functional.mse_loss(m(x),y);opt.zero_grad();loss.backward();opt.step()
 with torch.no_grad(): x,y=batch(val); print(d,epoch+1,'validation MSE',nn.functional.mse_loss(m(x),y).item())
w=list(m[0].weight.detach().cpu().T.flatten().tolist())+m[0].bias.detach().cpu().tolist()+(m[2].weight.detach().cpu().flatten()*500).tolist()+(m[2].bias.detach().cpu()*500).tolist()
p=pathlib.Path('axiom-neural.txt');tmp=p.with_suffix('.tmp');tmp.write_text('AXIOM32\n'+'\n'.join(map(str,w)));tmp.replace(p)
