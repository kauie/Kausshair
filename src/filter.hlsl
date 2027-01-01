Texture2D desktopImage : register(t0);
SamplerState imageSampler : register(s0);
cbuffer FilterParameters : register(b0) {
    float4 matchSettings; // source hue, hue radius, saturation floor, value floor
    float4 toneSettings;  // background offset, outline gain, background contrast, rotation
    float4 outputColor;
    float4 flags;         // original-view flag, outline boost
    float4 crossSettings;
    float4 crossFlags;
    float4 crossFill;
    float4 crossEdge;
    float4 crossCenter;
    float4 guideMarker;
};
struct VertexOutput { float4 position : SV_POSITION; float2 uv : TEXCOORD0; };
VertexOutput VSMain(uint id : SV_VertexID) {
    VertexOutput o;
    o.uv = float2((id << 1) & 2, id & 2);
    o.position = float4(o.uv * float2(2,-2) + float2(-1,1), 0, 1);
    return o;
}
float3 hsv(float3 c) {
    float maximum = max(c.r, max(c.g,c.b));
    float minimum = min(c.r, min(c.g,c.b));
    float delta = maximum-minimum;
    float hue = 0;
    if (delta > 0.00001) {
        if (maximum == c.r) hue = (c.g-c.b)/delta;
        else if (maximum == c.g) hue = (c.b-c.r)/delta+2;
        else hue = (c.r-c.g)/delta+4;
        hue = frac(hue/6+1)*360;
    }
    return float3(hue, maximum > 0 ? delta/maximum : 0, maximum);
}
float inkDistance(float2 p) {
    float halfSize = crossSettings.x * 0.5;
    float width = min(crossSettings.y, crossSettings.x) * 0.5;
    float gap = min(crossSettings.z * 0.5, halfSize - 0.5);
    float shape = crossFlags.x;
    float distance;
    if (shape == 3) distance = length(p) - halfSize;
    else if (shape == 2) distance = abs(length(p) - (halfSize-width)) - width;
    else {
        float2 box;
        if (shape == 4 && p.y < 0) box = float2(max(abs(p.x)-halfSize, gap-abs(p.x)), -p.y-width);
        else {
            if (shape == 1) p = float2(p.x+p.y,p.x-p.y)*0.7071067812;
            float major = max(abs(p.x),abs(p.y));
            float minor = min(abs(p.x),abs(p.y));
            box = float2(max(major-halfSize,gap-major),minor-width);
        }
        distance = min(max(box.x,box.y),0)+length(max(box,0));
    }
    if (crossFlags.z > 0.5 && shape != 3) distance = min(distance,length(p)-min(crossSettings.x,crossSettings.y)*0.5);
    return distance;
}
float4 PSMain(VertexOutput i) : SV_TARGET {
    float2 uv = i.uv;
    if (toneSettings.w == 2) uv = float2(uv.y,1-uv.x);
    else if (toneSettings.w == 3) uv = 1-uv;
    else if (toneSettings.w == 4) uv = float2(1-uv.y,uv.x);
    float3 original = desktopImage.Sample(imageSampler,uv).rgb;
    if (flags.x > 0.5) return float4(original,1);
    float3 colorInfo = hsv(original);
    float distance = abs(colorInfo.x-matchSettings.x);
    distance = min(distance,360-distance);
    float weight = (1-smoothstep(matchSettings.y*0.6,matchSettings.y,distance))
        * smoothstep(matchSettings.z,0.3,colorInfo.y)
        * smoothstep(matchSettings.w,0.20,colorInfo.z);
    weight += flags.y * weight * (1-weight);
    float gray = dot(original,float3(0.2126,0.7152,0.0722));
    gray = saturate((gray-0.5)*toneSettings.z+0.5+toneSettings.x);
    float3 outline = saturate(outputColor.rgb * (0.65+0.35*colorInfo.z) * toneSettings.y);
    float3 rendered = lerp(gray.xxx,outline,weight);
    float2 position = i.position.xy - crossCenter.xy;
    [branch] if (crossFlags.w > 0.5 && max(abs(position.x),abs(position.y)) <= crossSettings.x*0.5+3) {
        float d = inkDistance(position);
        float fill = saturate(0.5-d);
        float alpha = saturate(0.5+crossFlags.y-d);
        rendered = rendered*(1-alpha*crossSettings.w)
            + (crossFill.rgb*fill+crossEdge.rgb*(alpha-fill))*crossSettings.w;
    }
    [branch] if (guideMarker.z > 0.5) {
        float distance = length(position-guideMarker.xy);
        if (distance <= 4) rendered = distance <= 2 ? float3(1,0.757,0.929) : float3(0.082,0.063,0.098);
    }
    return float4(rendered,1);
}
