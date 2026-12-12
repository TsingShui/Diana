.class public final LJoinCopyRotation;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static evaluate(II)I
    .locals 3
    const/4 v0, 3
    if-gt p1, v0, :large
    xor-int v0, p1, p1
    goto :join

  :large
    const/4 v1, 5
  :start
    invoke-static {v1, p1}, LJoinCopyRotation;->mark(II)I
    move-result v1
  :end
    .catch Ljava/lang/IllegalArgumentException; {:start .. :end} :handler
    sub-int/2addr v0, v1
    move v2, v0
    move v0, p1
    move p1, v2

  :join
    add-int/lit8 p1, p1, 1
    move v2, v0
    move v0, p1
    move p1, v2
    goto :finish

  :handler
    move-exception v0
    const/16 v0, 9
    const/4 v1, 0
    invoke-static {v0, v1}, LJoinCopyRotation;->mark(II)I
    move-result v0
    sub-int v0, p1, v0

  :finish
    xor-int/2addr p0, p1
    sub-int/2addr p0, v0
    return p0
.end method
