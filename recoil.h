#ifndef KAUSSHAIR_RECOIL_H
#define KAUSSHAIR_RECOIL_H

#include <math.h>

typedef struct {
    double age;
    int pressed;
} RecoilState;
typedef struct { double x,y; } RecoilPoint;
#include "spray_profiles.h"

static double recoil_duration(int weapon){
    static const double durations[]={1.25,4.0,6.5,2.25,2.75,2.5,1.5};
    return weapon>=0 && weapon<7?durations[weapon]:durations[0];
}

static void recoil_reset(RecoilState *r){
    r->age=0;
    r->pressed=0;
}

// Smoothed screen-space estimates from standing and crouched sprays at 1080p.
static RecoilPoint recoil_profile(double age,int crouched,int weapon){
    if(weapon>0 && weapon<7){
        const RecoilPoint *profiles[][2]={{ares_s,ares_c},{odin_s,odin_c},{spectre_s,spectre_c},{phantom_s,phantom_c},{vandal_s,vandal_c},{frenzy_s,frenzy_c}};
        const RecoilPoint *points=profiles[weapon-1][!!crouched];
        int last=(int)round(recoil_duration(weapon)*4);
        if(age<=0)return points[0];
        if(age>=recoil_duration(weapon))return points[last];
        double position=age*4;int i=(int)position;double t=position-i;
        return (RecoilPoint){points[i].x+t*(points[i+1].x-points[i].x),points[i].y+t*(points[i+1].y-points[i].y)};
    }
    static const double time[]={0,.1,.2,.3,.4,.5,.6,.7,.8,1.0,1.25};
    static const double x[][11]={{0,0,0,0,-1,4,8,8,4,-4,-17},
                                  {0,0,-3,-1,-2,4,7,6,8,-3,-10}};
    static const double y[][11]={{0,0,0,0,-7,-28,-44,-53,-54,-53,-60},
                                  {0,0,0,0,0,-12,-27,-46,-43,-43,-47}};
    const double *px=x[!!crouched],*py=y[!!crouched];
    if(age<=0)return (RecoilPoint){0,0};
    for(int i=1;i<11;i++)if(age<time[i]){
        double t=(age-time[i-1])/(time[i]-time[i-1]);
        return (RecoilPoint){px[i-1]+t*(px[i]-px[i-1]),py[i-1]+t*(py[i]-py[i-1])};
    }
    return (RecoilPoint){px[10],py[10]};
}

static void recoil_tick(RecoilState *r,double dt,int weapon){
    if(dt<=0)return;
    if(r->pressed){
        r->age=fmin(recoil_duration(weapon),r->age+dt);
    }else if(r->age>0){
        r->age=fmax(0,r->age-dt*recoil_duration(weapon));
    }
}

static void recoil_offset(const RecoilState *r,int crouched,int weapon,double scale,double *x,double *y){
    RecoilPoint point=recoil_profile(r->age,crouched,weapon);
    *x=point.x*scale;
    *y=point.y*scale;
}

#endif
