struct Query {
 cash:u32, coin:u32, sale:u32, gear:f32,
 xp:f32, journey:f32, pace:f32, count:u32,
}
struct Offer {
 group:u32, price:u32, seconds:f32, income:u32,
}
struct Batch {
 q:Query,
 offers:array<Offer,8>,
}
@group(0) @binding(0) var<storage,read> rows:array<Batch>;
@group(0) @binding(1) var<storage,read_write> result:array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let i=id.x;
 if(i>=arrayLength(&rows)){return;}
 let q=rows[i].q;
 if(q.count>8u){result[i]=vec4<f32>(-1.0);return;}
 var cost:array<u32,256>;
 var need:array<u32,256>;
 var value:array<f32,256>;
 cost[0]=0u;
 need[0]=0u;
 value[0]=0.0;
 var best=vec3<f32>(0.0);
 var cap=q.cash;
 var start=1u;
 var last=0u;
 for(var j=0u;j<q.count;j++){
  let o=rows[i].offers[j];
  let bit=1u<<j;
  if(j==0u || o.group!=last){
   start=bit;
   cap+=o.income;
   last=o.group;
  }
  for(var m=0u;m<bit;m++){
   let k=bit+m;
   cost[k]=0u;
   value[k]=-1.0;
   if(m>=start || value[m]<0.0){continue;}
   let available=cap+q.coin+q.sale-cost[m];
   if(o.price>available){continue;}
   cost[k]=cost[m]+o.price;
   value[k]=value[m]+o.seconds;
   need[k]=max(need[m],cost[k]-min(cost[k],cap));
   let limits=vec3<u32>(0u,q.coin,q.coin+q.sale);
   let feasible=vec3<u32>(need[k])<=limits;
   best=select(best,max(best,vec3<f32>(value[k])),feasible);
  }
 }
 let gain=max(best.z,best.y+q.gear)-best.x;
 var world:World;
 world.pace=q.pace;
 world.journey=q.journey;
 world.experience=q.xp+gain*q.pace;
 let take=q.pace>0.0 && leaf_worth(world);
 result[i]=vec4<f32>(best.x,best.z,gain,select(0.0,1.0,take));
}
