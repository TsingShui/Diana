.class public final LLoopSnapshots;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static restore(II)I
    .locals 4
    const/4 v0, 0x0
    move v1, p0
    :goto_0
    const/4 v2, 0x3
    if-ge v0, v2, :cond_1
    if-ltz p0, :cond_0
    add-int/lit8 p1, v1, 0x0
    goto :goto_2
    :cond_0
    const/16 p1, 0xb
    :try_start_0
    invoke-static {p1, p0}, LLoopSnapshots;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :catch_0
    move-exception p1
    add-int/lit8 p1, v1, 0x1
    :goto_1
    move v3, v1
    move v1, p1
    move p1, v3
    :goto_2
    sub-int/2addr v1, p0
    add-int/lit8 v0, v0, 0x1
    move v3, v1
    move v1, p1
    move p1, v3
    goto :goto_0
    :cond_1
    return p1
.end method

.method public static rotate(II)I
    .locals 4
    const/4 v0, 0x0
    move v1, p0
    :goto_0
    const/4 v2, 0x3
    if-ge v0, v2, :cond_1
    const/4 p1, -0x1
    if-gt p1, p0, :cond_0
    add-int/lit8 p1, v1, 0x0
    goto :goto_2
    :cond_0
    const/16 p1, 0xb
    :try_start_0
    invoke-static {p1, p0}, LLoopSnapshots;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :catch_0
    move-exception p1
    const/4 p1, 0x5
    invoke-static {p1, v1}, LLoopSnapshots;->mark(II)I
    move-result p1
    sub-int p1, v1, p1
    :goto_1
    move v3, v1
    move v1, p1
    move p1, v3
    :goto_2
    const/4 v2, 0x6
    invoke-static {v2, p0}, LLoopSnapshots;->mark(II)I
    move-result v2
    sub-int/2addr v1, v2
    add-int/lit8 v0, v0, 0x1
    move v3, v1
    move v1, p1
    move p1, v3
    goto :goto_0
    :cond_1
    return p1
.end method
