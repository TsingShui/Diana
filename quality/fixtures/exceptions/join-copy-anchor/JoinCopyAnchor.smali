.class public final LJoinCopyAnchor;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static evaluate(II)I
    .locals 2
    const/4 v0, -1
    if-ne p1, v0, :other

    const/4 v0, 5
  :start
    invoke-static {v0, p1}, LJoinCopyAnchor;->mark(II)I
    move-result v0
    add-int/2addr v0, p0
    goto :join

  :other
    const/4 v0, 6
    invoke-static {v0, p0}, LJoinCopyAnchor;->mark(II)I
    move-result v0
  :end
    .catch Ljava/lang/IllegalArgumentException; {:start .. :end} :handler
    xor-int/2addr v0, p0
    move v1, v0
    move v0, p0
    move p0, v1

  :join
    sub-int/2addr p0, v0
    goto :finish

  :handler
    move-exception v0
    xor-int/lit8 v0, p0, 1
    move v1, v0
    move v0, p0
    move p0, v1

  :finish
    mul-int/lit8 p0, p0, 21
    mul-int/lit8 p1, p1, 2
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
.end method
