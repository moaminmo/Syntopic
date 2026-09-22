from pathlib import Path
import json, csv
import numpy as np
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, Rectangle
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
HERE=Path(__file__).resolve().parent
C=json.loads((HERE/'figure-config.json').read_text(encoding='utf-8'))
plt.rcParams.update({'font.family':'DejaVu Sans','font.size':11,'text.color':'#eaf2f8','axes.labelcolor':'#bfd0df','xtick.color':'#bfd0df','ytick.color':'#bfd0df','axes.edgecolor':'#385067','svg.fonttype':'none'})
fig=plt.figure(figsize=(12,6.75),facecolor='#091622')
fig.text(.055,.92,C['title'].upper(),fontsize=13,fontweight='bold',color=C['accent'])
fig.text(.055,.835,C['headline'],fontsize=25,fontweight='bold')
fig.text(.055,.778,C['subtitle'],fontsize=10,color='#bfd0df')
def panel():
    ax=fig.add_axes([.075,.20,.57,.48],facecolor='#102232')
    ax.spines[['top','right']].set_visible(False)
    ax.grid(alpha=.14,color='#b9cfe0',axis='y');ax.set_axisbelow(True)
    return ax
for i,(value,label) in enumerate(C['cards']):
    y=.535-i*.175
    fig.add_artist(FancyBboxPatch((.70,y),.255,.135,boxstyle='round,pad=0.012',facecolor='#152c3e',edgecolor='#284459',transform=fig.transFigure))
    fig.text(.714,y+.073,value,fontsize=18 if len(value)<15 else 13,fontweight='bold',color=C['accent'])
    fig.text(.714,y+.025,label,fontsize=8.1,color='#bfd0df')
fig.text(.055,.085,'HEADLESS DEMO  /  SOURCE + INPUTS + OUTPUTS INCLUDED',fontsize=9,color=C['accent'])
fig.text(.055,.046,'Recorded fixture results. See publication/README.md for reproduction and scope.',fontsize=8,color='#a8bdce')
d=json.loads((HERE/'demo.json').read_text());ax=panel();points=np.array(d['points']);path=d['path']
for a,b in d['edges']:ax.plot(points[[a,b],0],points[[a,b],1],color='#597084',linewidth=2)
ax.plot(points[path,0],points[path,1],color=C['accent'],linewidth=5);ax.scatter(points[:,0],points[:,1],s=110,c=C['accent'],zorder=5)
for i,label in [(0,'0'),(1,'1'),(2,'2 / 4'),(3,'3')]:ax.annotate(label,points[i,:2],xytext=(8,10),textcoords='offset points',fontsize=13)
ax.set(xlim=(-.3,2.4),ylim=(-.5,3.6),xlabel='x [fixture units]',ylabel='y [fixture units]')
ax.text(.06,.43,'Nodes 2 and 4 share coordinates.\nTheir edge has zero length.',transform=ax.transAxes,fontsize=9)

fig.savefig(HERE/'evidence.png',dpi=160,facecolor=fig.get_facecolor())
fig.savefig(HERE/'evidence.svg',facecolor=fig.get_facecolor(),metadata={'Date':None})
plt.close(fig)
