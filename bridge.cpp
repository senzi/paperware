#include <windows.h>
#include <commctrl.h>
#include <stdio.h>
#include <math.h>
#include "bzlib/bzlib.h"
#define MAINPROG
#define MAXPATH MAX_PATH
#define strnicmp _strnicmp
#include "core.inc"
static_assert(sizeof(t_data)==128 && sizeof(t_superdata)==128,"layout");
void Reporterror(char*s){fprintf(stderr,"%s\n",s);}
void Message(char*,int){}
void Updatebuttons(){}
void Setdisplaymode(int){}
void Initqualitymap(int,int){}
void Addblocktomap(int,int,int){}
void Displayblockimage(t_procdata*,int,int,int,t_data*){}
void Updatefileinfo(int,t_fproc*){}
int Saverestoredfile(int,int){return -1;}
// Fixed 600 dpi test sheets. DIB rows are bottom-up.
extern "C" int render(uchar* src,int len,const char* name,int page,uchar* dst,int pitch,int nx,int ny,int width){
 t_printdata p={};
 const int gap=pitch>=6?2:1; // leave one white sample at the target scan resolution
 p.dx=p.dy=pitch; p.px=p.py=pitch-gap; p.border=16*pitch; p.printborder=1;
 p.nx=nx; p.ny=ny; p.width=width;
 p.redundancy=5; p.pagesize=((p.nx*p.ny-7)/6)*450;
 p.outbmp[0]='x'; p.drawbits=dst; p.buf=src;
 p.frompage=p.topage=page;
 p.datasize=p.alignedsize=(len+15)&~15;
 auto &s=p.superdata;
 s.addr=SUPERBLOCK; s.datasize=p.alignedsize; s.origsize=len;
 s.pagesize=p.pagesize; s.filecrc=Crc16(src,p.alignedsize);
 strncpy(s.name,name,63);
 Printnextpage(&p);
 int groups=(min(p.pagesize,p.datasize-page*p.pagesize)+449)/450;
 return max(3,((groups+1)*6+nx)/nx)*35*pitch+33*pitch-gap;
}
extern "C" int scan(uchar* pixels,int w,int h){
 page_accepted=false;
 t_procdata d={};
 Startbitmapdecoding(&d,pixels,w,h);
 while(d.step) Nextdataprocessingstep(&d);
 d.data=nullptr; // Rust owns pixels
 Freeprocdata(&d);
 auto &f=fproc[0];
 fprintf(stderr,"good=%d bad=%d recovered=%d\n",f.goodblocks,f.badblocks,f.recoveredblocks);
 return page_accepted && f.busy && !fproc[1].busy && d.superblock.addr==SUPERBLOCK;
}
extern "C" int collect(uchar* out,int limit){
 auto &f=fproc[0];
 if(!f.busy || f.mode || f.ndata!=f.nblock || f.origsize>f.datasize ||
    f.datasize>limit || Crc16(f.data,f.datasize)!=f.filecrc) return 0;
 memcpy(out,f.data,f.origsize);
 return f.origsize;
}
void Stopprinting(t_printdata*){}
