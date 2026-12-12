.class public final LLoopFlags;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method static native isBelow(I)Z
.end method

.method public static word(II)I
    .locals 4
    invoke-static {p0}, LLoopFlags;->isBelow(I)Z
    move-result v0
    xor-int/lit8 v0, v0, 0x1
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    if-ge v2, p1, :cond_2
    const/4 v3, 0x4
    invoke-static {v3, v2}, LLoopFlags;->mark(II)I
    move-result v3
    if-ne v3, p0, :cond_0
    move v0, v1
    :cond_0
    if-nez v0, :cond_1
    goto :goto_1
    :cond_1
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_2
    :goto_1
    return v0
.end method

.method public static use(II)I
    .locals 4
    invoke-static {p0}, LLoopFlags;->isBelow(I)Z
    move-result v0
    xor-int/lit8 v0, v0, 0x1
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    if-ge v2, p1, :cond_2
    const/4 v3, 0x4
    invoke-static {v3, v2}, LLoopFlags;->mark(II)I
    move-result v3
    if-ne v3, p0, :cond_0
    move v0, v1
    :cond_0
    if-nez v0, :cond_1
    goto :goto_1
    :cond_1
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_2
    :goto_1
    const/16 p0, 0x8
    invoke-static {p0, v0}, LLoopFlags;->mark(II)I
    move-result p0
    return p0
.end method

.method public static test(II)I
    .locals 4
    invoke-static {p0}, LLoopFlags;->isBelow(I)Z
    move-result v0
    const/4 v1, 0x1
    if-eq v0, v1, :cond_0
    return v0
    :cond_0
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    if-ge v2, p1, :cond_3
    const/4 v3, 0x4
    invoke-static {v3, v2}, LLoopFlags;->mark(II)I
    move-result v3
    if-ne v3, p0, :cond_1
    move v0, v1
    :cond_1
    if-nez v0, :cond_2
    goto :goto_1
    :cond_2
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_3
    :goto_1
    return v0
.end method
