.class public final Lfixture/Display;
.super Ljava/lang/Object;

.method static native publish(IJ)V
.end method

.method public static render(IJII)V
    .locals 1
    invoke-static/range {p0 .. p4}, Lfixture/Numbers;->select(IJII)I
    move-result v0
    invoke-static {v0, p1, p2}, Lfixture/Display;->publish(IJ)V
    return-void
.end method
