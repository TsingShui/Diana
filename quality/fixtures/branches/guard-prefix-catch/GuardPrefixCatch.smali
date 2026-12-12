.class public final LGuardPrefixCatch;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method static native pair(II)I
.end method

.method public static evaluate(II)I
    .locals 3
    if-ltz p0, :bypass

  :start
    const/4 v0, 1
    invoke-static {v0, p0}, LGuardPrefixCatch;->mark(II)I
    move-result v0
    if-gt v0, p1, :keep
    add-int/lit8 p1, p1, 3

  :keep
    const/4 v0, 2
    invoke-static {v0, p0}, LGuardPrefixCatch;->mark(II)I
    move-result v0
    const/4 v1, 3
    invoke-static {v1, p1}, LGuardPrefixCatch;->mark(II)I
    move-result v1
    invoke-static {v0, v1}, LGuardPrefixCatch;->pair(II)I
    move-result v2
  :end
    .catch Ljava/lang/IllegalArgumentException; {:start .. :end} :handler
    return v2

  :handler
    move-exception v2
    const/4 v0, 4
    invoke-static {v0, p0}, LGuardPrefixCatch;->mark(II)I
    move-result v1
    return v1
  :bypass
    return p1
.end method
