#version 300 es
// Cardify visualizer: the styles behind "Make your own"
// Fragment shader. Draw one full-screen triangle; inputs are listed in README.md.
precision highp float;
uniform vec2 R;uniform float T,E,B,M,H,L,K;uniform sampler2D S,P,G;
uniform vec3 DA,DB;uniform vec4 D1,D2,D3;uniform float DC;
out vec4 o;
#define PI 3.14159265
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
vec2 h22(vec2 p){float n=h21(p);return vec2(n,h21(p+n));}
float n2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+1.),f.x),f.y);}
float fbm(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*n2(p);p=mat2(1.6,1.2,-1.2,1.6)*p;a*=.5;}return s;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float lev(float x){return pow(min(texture(S,vec2(clamp(x,0.,1.),.25)).r*D1.y,1.15),1.15);}
float soft(float x){float s=0.,n=0.;for(int i=-6;i<=6;i++){float d=float(i),w=exp(-d*d*.09);s+=w*lev(abs(x+d*.0095));n+=w;}return s/n;}
float dots(vec2 q,float l){return textureLod(P,q,l).r;}
float bloom(vec2 q,float l){vec2 s=exp2(l)*.75/R;return (dots(q+s,l)+dots(q-s,l)+dots(q+vec2(s.x,-s.y),l)+dots(q+vec2(-s.x,s.y),l))*.25;}
float wav(float x){return (texture(S,vec2(clamp(x,0.,1.),.75)).r*2.-1.)*D1.y;}
vec3 post(vec3 c,vec2 f){c=max(c,0.);c=c*1.25/(1.+c*.3);vec2 q=f/R-.5;c*=1.-.45*dot(q,q);c+=(h21(f+fract(T*.37)*311.)-.5)*.02;return c;}

void main(){vec2 f=gl_FragCoord.xy,u=(f-.5*R)/min(R.x,R.y);
float b=min(B*D1.y,1.2),k=min(K*D1.y,1.2),amp=D1.z,glow=D1.w,N=floor(D2.y),wide=D2.w,hw=.5*R.x/min(R.x,R.y),hh=.5*R.y/min(R.x,R.y);
vec3 c=vec3(0);
if(D3.z>.5){
 vec2 g=(f/R-.5)/(1.02+k*.025);float a=R.x/R.y;
 if(a>D3.w)g.y*=D3.w/a;else g.x*=a/D3.w;
 c=texture(G,vec2(g.x+.5,.5-g.y)).rgb*(1.-D3.y);
}else{
 float fog=fbm(u*2.-normalize(u+1e-4)*E*.05);
 c=vec3(.014,.014,.022)+mix(DA,DB,clamp(u.y+.5,0.,1.))*fog*fog*.28*(.35+L)*(1.-D3.y);
}
float pr=length(u),pa=atan(u.x,u.y),pl=log(max(pr,1e-3));
for(int i=0;i<3;i++){float fi=float(i);
 vec2 g=vec2(pa/(2.*PI)*(40.+fi*26.),(pl-E*(.2+fi*.08))*(7.+fi*3.));
 vec2 id=floor(g),q=fract(g)-.5,p=(h22(id+fi*17.)-.5)*.6;
 float on=step(1.-D3.x*.7,h21(id+fi*3.1));
 c+=mix(vec3(1.),DB,.4)*smoothstep(.14,.02,length(q-p))*on*smoothstep(.18,.5,pr)*(.2+fi*.1+k*.5);}
vec2 q=rot(D2.z)*u;
float r=length(q),t=atan(q.x,q.y),x=abs(t)/PI,R0=D2.x+b*.02+k*.03;
int style=int(D1.x+.5);
float solid=0.,halo=0.,mixer=0.;
if(style==0){
 vec2 at=f/R;float d=dots(at,0.),near=bloom(at,1.5),v=d*.75+near*.45;
 solid=smoothstep(.0,.3,v)*.92;mixer=smoothstep(.12,.95,v);
 halo=bloom(at,3.)*.7+bloom(at,5.)*1.1;c+=DB*smoothstep(.85,1.5,v)*.35;
}else if(style==1){
 float bi=floor(x*N),s=lev((bi+.5)/N*.72),in0=R0+.016,len=.008+s*.19*amp*(1.+k*.2);
 float arc=abs(fract(x*N)-.5)*PI*r/N,w=mix(.0016,PI*R0/N*.48,wide);
 float bar=smoothstep(w+.0015,w,arc)*step(in0,r);
 solid=bar*smoothstep(in0+len+.002,in0+len,r);
 halo=smoothstep(w*3.+.012,0.,arc)*step(in0,r)*exp(-max(r-in0-len,0.)*30.)*s*.8;
 mixer=(r-in0)/(.19*amp+.02);
}else if(style==2){
 for(int i=0;i<3;i++){float fi=float(i),e=R0+.012+soft(x*.62+fi*.03)*.2*amp*(1.-fi*.27);
  float body=smoothstep(e+.003,e-.001,r)*step(R0,r);
  solid=max(solid,body*(.35+fi*.3));mixer=mix(mixer,1.-fi*.45,body);
  halo+=exp(-abs(r-e)*(70.-fi*12.))*.5;}
}else if(style==3){
 float n=max(24.,N*1.5);
 for(int i=0;i<9;i++){float fi=float(i),ai=(t+PI)/(2.*PI)*n+fi*.5,ci=(floor(ai)+.5-fi*.5)/n*2.*PI-PI;
  float s=soft(abs(ci)/PI*.7),rr=R0+.02+fi*(.007+s*.028*amp);
  vec2 d=vec2((fract(ai)-.5)*2.*PI*rr/n,r-rr);
  float sz=mix(.0018,.006,wide)*(1.-fi*.07)*(.6+s);
  solid=max(solid,smoothstep(sz+.0015,sz,length(d))*(1.-fi*.075));
  halo+=exp(-length(d)*150.)*.35*s;mixer=mix(mixer,fi/8.,smoothstep(sz*2.,0.,length(d)));}
}else if(style==4){
 float ox=abs(q.x)-R0-.022,step0=max(hw-R0-.05,.1)/N,bi=floor(ox/step0),s=lev((bi+.5)/N*.8);
 float fall=1.-.45*bi/N,ht=.004+s*.24*amp*fall,w=mix(.12,.46,wide);
 float inside=step(0.,ox)*step(bi,N-1.),bar=smoothstep(w+.06,w,abs(fract(ox/step0)-.5))*inside;
 solid=bar*smoothstep(ht+.002,ht,abs(q.y));
 halo=inside*exp(-max(abs(q.y)-ht,0.)*28.)*s*.45;mixer=bi/N;
}else if(style==5){
 float step0=2.*hw/N,px=u.x+hw,bi=floor(px/step0),s=lev(abs((bi+.5)/N*2.-1.)*.8),ht=.006+s*.42*amp,y=u.y+hh,w=mix(.12,.46,wide);
 float bar=smoothstep(w+.06,w,abs(fract(px/step0)-.5));
 solid=bar*smoothstep(ht+.002,ht,y);halo=exp(-max(y-ht,0.)*22.)*s*.4;mixer=y/(.42*amp+.01);
}else if(style==6){
 float px=u.x/hw*.5+.5,env=smoothstep(0.,.2,px)*smoothstep(1.,.8,px),th=mix(.0015,.009,wide);
 for(int i=0;i<3;i++){float fi=float(i),y=wav(fract(px*(1.-fi*.12)+fi*.05))*.34*amp*env*(1.-fi*.3)*(mod(fi,2.)<.5?1.:-1.);
  float d=abs(q.y-y)/(1.+fi*.4),l=smoothstep(th+.002,th,d)*(1.-fi*.28);
  solid=max(solid,l);halo+=exp(-d*34.)*.45*(1.-fi*.25);mixer=mix(mixer,fi*.5,l);}
}else{
 vec2 h=abs(q);float hexr=max(h.x*.866+h.y*.5,h.y),z=log(max(hexr,1e-3))*3.2-E*.7,id=floor(z),s=lev(.05+.75*h21(vec2(id,3.)));
 float w=mix(.05,.3,wide)*(.4+s*amp),d=abs(fract(z)-.5);
 solid=smoothstep(w+.05,w,d)*smoothstep(R0*.9,R0*1.5,hexr)*(.25+s);
 halo=exp(-d*7.)*s*.45*smoothstep(R0*.8,R0*1.6,hexr);mixer=fract(id*.37);
}
vec3 col=mix(DA,DB,clamp(mixer,0.,1.));
c=mix(c,col*(1.05+k*.35),clamp(solid,0.,1.));
c+=col*halo*glow*(.6+k*.5);
if(DC>.5){
 float d=length(u),disc=smoothstep(R0+.002,R0-.002,d);
 c+=mix(vec3(1.),DB,.25)*smoothstep(.005,0.,abs(d-R0-.005))*(.55+k*.7);
 c=mix(c,vec3(.02)+DA*.06,disc);
}
o=vec4(post(c,f),1.);}
