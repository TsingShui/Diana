.class public final LGuardSnapshots;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static route(II)I
    .locals 2
    const/16 v0, 0x9
    const/4 v1, 0x3
    invoke-static {v0, v1}, LGuardSnapshots;->mark(II)I
    move-result v0
    sub-int/2addr p0, v0
    if-ge p1, p0, :cond_0
    const/4 p1, 0x2
    goto :goto_0
    :cond_0
    const/4 p0, 0x1
    invoke-static {v1, p0}, LGuardSnapshots;->mark(II)I
    move-result p0
    const/4 p1, 0x4
    :goto_0
    invoke-static {p1, p0}, LGuardSnapshots;->mark(II)I
    move-result p0
    return p0
.end method

.method public static join(II)I
    .locals 2
    sub-int/2addr p1, p0
    const/4 v0, 0x7
    invoke-static {v0, p0}, LGuardSnapshots;->mark(II)I
    move-result v0
    const/16 v1, 0x8
    invoke-static {v1, v0}, LGuardSnapshots;->mark(II)I
    const/16 v0, 0x9
    const/4 v1, 0x3
    invoke-static {v0, v1}, LGuardSnapshots;->mark(II)I
    move-result v0
    sub-int/2addr p0, v0
    if-ge p1, p0, :cond_0
    const/4 p1, 0x2
    goto :goto_0
    :cond_0
    const/4 p0, 0x1
    invoke-static {v1, p0}, LGuardSnapshots;->mark(II)I
    move-result p0
    const/4 p1, 0x4
    :goto_0
    invoke-static {p1, p0}, LGuardSnapshots;->mark(II)I
    move-result p0
    return p0
.end method

.method public static prefix(II)I
    .locals 5
    const/4 v0, 0x1
    invoke-static {v0, p1}, LGuardSnapshots;->mark(II)I
    move-result v1
    const/4 v2, 0x0
    :goto_0
    const/4 v3, 0x3
    if-ge v2, v3, :cond_4
    const/16 v4, 0x8
    invoke-static {v4, p0}, LGuardSnapshots;->mark(II)I
    move-result v4
    not-int v4, v4
    add-int/2addr v1, v4
    if-le p0, p1, :cond_0
    add-int/lit8 p1, p1, -0x1
    goto :goto_1
    :cond_0
    const/16 v4, 0x9
    invoke-static {v4, p1}, LGuardSnapshots;->mark(II)I
    move-result v4
    xor-int/2addr p1, v4
    if-ge p1, v0, :cond_1
    goto :goto_2
    :cond_1
    const/16 v4, 0xb
    invoke-static {v4, v3}, LGuardSnapshots;->mark(II)I
    move-result v4
    if-ne v4, p0, :cond_2
    if-lt p1, v0, :cond_3
    :cond_2
    const/16 v4, 0xc
    invoke-static {v4, v3}, LGuardSnapshots;->mark(II)I
    move-result v3
    xor-int/2addr v3, v0
    add-int/2addr v1, v3
    :cond_3
    :goto_1
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_4
    :goto_2
    xor-int/2addr p0, v1
    sub-int/2addr p0, p1
    return p0
.end method
