#ifndef KAUSSHAIR_RECOIL_H
#define KAUSSHAIR_RECOIL_H

#include <math.h>

typedef struct {
    double age, mouse_x, mouse_y;
    int pressed;
} RecoilState;

static void recoil_reset(RecoilState *r){
    r->age=r->mouse_x=r->mouse_y=0;
    r->pressed=0;
}

// Approximate stationary Stinger hip-fire displacement, measured at 1080p.
static double recoil_profile(double age){
    static const double time[]={0,.125,.25,.40,.60,.80,1.25};
    static const double pixels[]={0,10,30,58,120,133,135};
    if(age<=0)return 0;
    for(int i=1;i<7;i++)if(age<time[i]){
        double t=(age-time[i-1])/(time[i]-time[i-1]);
        return pixels[i-1]+t*(pixels[i]-pixels[i-1]);
    }
    return pixels[6];
}

static void recoil_tick(RecoilState *r,double dt){
    if(dt<=0)return;
    if(r->pressed){
        r->age=fmin(1.25,r->age+dt);
    }else if(r->age>0){
        double previous=r->age;
        r->age=fmax(0,r->age-dt*1.25);
        r->mouse_x*=r->age/previous;
        r->mouse_y*=r->age/previous;
    }else{
        r->mouse_x=r->mouse_y=0;
    }
}

static void recoil_move(RecoilState *r,long dx,long dy){
    if(!r->pressed)return;
    r->mouse_x=fmax(-4000,fmin(4000,r->mouse_x+dx));
    r->mouse_y=fmax(-4000,fmin(4000,r->mouse_y+dy));
}

static void recoil_offset(const RecoilState *r,double scale,double gain,double *x,double *y){
    double limit=220*scale;
    *x=fmax(-limit,fmin(limit,-r->mouse_x*gain*scale));
    *y=fmax(-limit,fmin(limit,(recoil_profile(r->age)-r->mouse_y*gain)*scale));
}

#endif
