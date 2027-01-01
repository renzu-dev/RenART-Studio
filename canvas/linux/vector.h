// Render the editor's cubic paths into Cairo's premultiplied ARGB format.
typedef struct { float x,y; } Point;
size_t renart_outline(const W *text,const W *face,int weight,float size,Point *points,guint8 *kinds,size_t cap) {
    DC dc={0};
    dc.surface=cairo_image_surface_create(CAIRO_FORMAT_A8,1,1);
    dc.cr=cairo_create(dc.surface);
    dc.font=CreateFontW(-MAX(1,(int)round(size)),0,0,0,weight,0,0,0,0,0,0,0,0,face);
    PangoLayout *p=layout(&dc,text,-1);
    pango_cairo_layout_path(dc.cr,p);
    cairo_path_t *path=cairo_copy_path(dc.cr);
    size_t n=0;
    for(int i=0;i<path->num_data;) {
        cairo_path_data_t *cmd=&path->data[i];
        int count=cmd->header.length;
        if(n+count-1>cap) { n=0; break; }
        for(int j=1;j<count;j++) {
            points[n]=(Point){cmd[j].point.x,cmd[j].point.y};
            kinds[n++]=cmd->header.type==CAIRO_PATH_MOVE_TO?0:count==4?3:1;
        }
        i+=count;
    }
    cairo_path_destroy(path);
    g_object_unref(p);
    DeleteObject(dc.font);
    cairo_destroy(dc.cr);
    cairo_surface_destroy(dc.surface);
    return n;
}
static U premultiply(U c) {
    U a=c>>24;
    if(a==255) return c;
    U result=a<<24;
    for(int i=0;i<24;i+=8) result|=((((c>>i)&255)*a+127)/255)<<i;
    return result;
}
H renart_begin(U *data,U w,U h) {
    for(size_t i=0;i<(size_t)w*h;i++) data[i]=premultiply(data[i]);
    cairo_surface_t *s=cairo_image_surface_create_for_data((guint8*)data,CAIRO_FORMAT_ARGB32,w,h,4*w);
    cairo_t *ctx=cairo_create(s);
    cairo_surface_destroy(s);
    if(cairo_status(ctx)) { cairo_destroy(ctx); return 0; }
    cairo_set_line_cap(ctx,CAIRO_LINE_CAP_ROUND);
    cairo_set_line_join(ctx,CAIRO_LINE_JOIN_ROUND);
    return (H)ctx;
}
int renart_end(cairo_t *ctx) {
    cairo_surface_t *s=cairo_get_target(ctx);
    cairo_surface_flush(s);
    int ok=!cairo_status(ctx) && !cairo_surface_status(s);
    U *data=(U*)cairo_image_surface_get_data(s);
    size_t len=(size_t)cairo_image_surface_get_width(s)*cairo_image_surface_get_height(s);
    for(size_t i=0;i<len;i++) {
        U c=data[i],a=c>>24;
        if(a && a<255) {
            U result=a<<24;
            for(int k=0;k<24;k+=8) result|=MIN(255,(((c>>k)&255)*255+a/2)/a)<<k;
            data[i]=result;
        }
    }
    cairo_destroy(ctx);
    return ok;
}
static void rgba(cairo_t *ctx,U c) {
    cairo_set_source_rgba(ctx,((c>>16)&255)/255.,((c>>8)&255)/255.,(c&255)/255.,(c>>24)/255.);
}
void renart_path(cairo_t *ctx,const Point *p,const guint8 *kinds,size_t n,const U *colors,const float *style,int even) {
    cairo_new_path(ctx);
    for(size_t i=0;i<n;i++) {
        switch(kinds[i]&7) {
        case 0:cairo_move_to(ctx,p[i].x,p[i].y);break;
        case 1:cairo_line_to(ctx,p[i].x,p[i].y);break;
        case 3:
            if(i+2>=n) return;
            cairo_curve_to(ctx,p[i].x,p[i].y,p[i+1].x,p[i+1].y,p[i+2].x,p[i+2].y);
            i+=2;
            break;
        }
        if(kinds[i]&128) cairo_close_path(ctx);
    }
    cairo_set_fill_rule(ctx,even?CAIRO_FILL_RULE_EVEN_ODD:CAIRO_FILL_RULE_WINDING);
    if(colors[0]) {
        if(colors[1] && style[1]-style[0]>.01) {
            cairo_pattern_t *grad=cairo_pattern_create_linear(0,style[0],0,style[1]);
            for(int i=0;i<2;i++) {
                U c=colors[i];
                cairo_pattern_add_color_stop_rgba(grad,i,((c>>16)&255)/255.,((c>>8)&255)/255.,(c&255)/255.,(c>>24)/255.);
            }
            cairo_set_source(ctx,grad);
            cairo_pattern_destroy(grad);
        } else rgba(ctx,colors[0]);
        cairo_fill_preserve(ctx);
    }
    if(colors[2] && style[2]>0) {
        rgba(ctx,colors[2]);
        cairo_set_line_width(ctx,style[2]);
        cairo_stroke(ctx);
    }
    cairo_new_path(ctx);
}
int renart_place(cairo_t *ctx,const Point *p,const U *data,U w,U h,double alpha) {
    if(!w || !h) return 0;
    cairo_surface_t *src=cairo_image_surface_create(CAIRO_FORMAT_ARGB32,w,h);
    if(cairo_surface_status(src)) { cairo_surface_destroy(src); return 0; }
    U *dst=(U*)cairo_image_surface_get_data(src);
    for(size_t i=0;i<(size_t)w*h;i++) dst[i]=premultiply(data[i]);
    cairo_surface_mark_dirty(src);
    cairo_save(ctx);
    cairo_matrix_t mat={(p[1].x-p[0].x)/w,(p[1].y-p[0].y)/w,(p[2].x-p[0].x)/h,(p[2].y-p[0].y)/h,p[0].x,p[0].y};
    cairo_transform(ctx,&mat);
    cairo_rectangle(ctx,0,0,w,h);
    cairo_clip(ctx);
    cairo_set_source_surface(ctx,src,0,0);
    cairo_pattern_set_extend(cairo_get_source(ctx),CAIRO_EXTEND_PAD);
    cairo_paint_with_alpha(ctx,alpha);
    cairo_restore(ctx);
    cairo_surface_destroy(src);
    return !cairo_status(ctx);
}
