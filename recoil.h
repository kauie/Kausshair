#ifndef KAUSSHAIR_RECOIL_H
#define KAUSSHAIR_RECOIL_H

#include <math.h>

typedef struct {
    double age;
    int pressed;
} RecoilState;
typedef struct { double x,y; } RecoilPoint;

static void recoil_reset(RecoilState *r){
    r->age=0;
    r->pressed=0;
}

// Smoothed screen-space estimate from visible impacts in six sprays at 1080p.
static RecoilPoint recoil_profile(double age){
    static const double time[]={0,.1,.2,.3,.4,.5,.6,.7,.8,1.0,1.25};
    static const double x[]={0,0,0,0,-1,4,8,8,4,-4,-17};
    static const double y[]={0,0,0,0,-7,-28,-44,-53,-54,-53,-60};
    if(age<=0)return (RecoilPoint){0,0};
    for(int i=1;i<11;i++)if(age<time[i]){
        double t=(age-time[i-1])/(time[i]-time[i-1]);
        return (RecoilPoint){x[i-1]+t*(x[i]-x[i-1]),y[i-1]+t*(y[i]-y[i-1])};
    }
    return (RecoilPoint){x[10],y[10]};
}

static void recoil_tick(RecoilState *r,double dt){
    if(dt<=0)return;
    if(r->pressed){
        r->age=fmin(1.25,r->age+dt);
    }else if(r->age>0){
        r->age=fmax(0,r->age-dt*1.25);
    }
}

static void recoil_offset(const RecoilState *r,double scale,double *x,double *y){
    RecoilPoint point=recoil_profile(r->age);
    *x=point.x*scale;
    *y=point.y*scale;
}

#endif
