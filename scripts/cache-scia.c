#include <stdio.h>
#include <string.h>
#include <stdint.h>
// D-cache Cortex-M7: 32 KB, 4 vie, righe da 32 byte (LRU come approssimazione)
static uint32_t tag[256][4],ag[256][4],dirty[256][4],T; static long miss,wb,acc;
static void a(uint32_t ad,int w){acc++;uint32_t l=ad>>5;int s=l&255;T++;int v=0;
 for(int i=0;i<4;i++)if(tag[s][i]==l+1){ag[s][i]=T;dirty[s][i]|=w;return;}
 for(int i=1;i<4;i++)if(ag[s][i]<ag[s][v])v=i;
 miss++;if(dirty[s][v])wb++;tag[s][v]=l+1;ag[s][v]=T;dirty[s][v]=w;}
enum{F0,F1,F2,F3,A1L,D1L,A2L,D2L,A1R,D1R,A2R,D2R,NL};
static const int N[NL]={512,512,1024,1024,2048,16384,8192,16384,4096,16384,8192,8192};
static uint32_t base[NL],w[NL];
static void tap(int l,int d){a(base[l]+4*((w[l]-d)&(N[l]-1)),0);}
static void rd(int l,double d){tap(l,(int)d);tap(l,(int)d+1);}
static void wr(int l){a(base[l]+4*w[l],1);w[l]=(w[l]+1)&(N[l]-1);}
int main(){for(int caso=0;caso<2;caso++){for(int sz=0;sz<3;sz++){double size=(double[]){.5,1,1.5}[sz],s=size*48000/29761.,q=48000/29761.;
 memset(tag,0,sizeof tag);memset(ag,0,sizeof ag);memset(dirty,0,sizeof dirty);
 uint32_t b=0x80a00100+2*2*96512;for(int i=0;i<NL;i++){base[i]=b;b+=4*N[i]+4;w[i]=caso?(i*168)&(N[i]-1):0;}
 long fr=0;uint32_t dw=0;const int R=96512;
 for(int n=0;n<480000;n++){ if(n==240000)miss=wb=acc=0;
  uint32_t r=0x80a00100;int dd=18000;for(int c=0;c<2;c++){uint32_t rr=r+c*2*R;a(rr+2*((dw+R-dd)%R),0);a(rr+2*((dw+R-dd-1)%R),0);a(rr+2*dw,1);}dw=(dw+1)%R;
  double di[4]={142,107,379,277};for(int i=0;i<4;i++){rd(i,di[i]*q);wr(i);}
  rd(D2R,3163*s);rd(D2L,3720*s);
  rd(A1L,688*s);wr(A1L);wr(D1L);rd(D1L,4453*s);rd(A2L,1800*s);wr(A2L);wr(D2L);
  rd(A1R,924*s);wr(A1R);wr(D1R);rd(D1R,4217*s);rd(A2R,2656*s);wr(A2R);wr(D2R);
  int k[14][2]={{D1R,266},{D1R,2974},{A2R,1913},{D2R,1996},{D1L,1990},{A2L,187},{D2L,1066},{D1L,353},{D1L,3627},{A2L,1228},{D2L,2673},{D1R,2111},{A2R,335},{D2R,121}};
  for(int i=0;i<14;i++)tap(k[i][0],(int)(k[i][1]*s));}
 printf("%s size %.1f: accessi %.1f, mancati %.2f, riscritti %.2f per campione\n",caso?"sfalsato":"oggi    ",size,acc/240000.,miss/240000.,wb/240000.);}}}
