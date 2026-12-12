.class public final LLoopFlagsNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method static native isBelow(I)Z
.end method

.method public static probe(II)I
    .locals 6
    invoke-static {p0}, LLoopFlagsNested;->isBelow(I)Z
    move-result v0
    const/4 v1, 0x1
    xor-int/2addr v0, v1
    if-eq v0, v1, :cond_0
    const/16 p0, 0xc
    :goto_0
    invoke-static {p0, v0}, LLoopFlagsNested;->mark(II)I
    move-result p0
    return p0
    :cond_0
    const/4 v1, 0x0
    move v2, v1
    :goto_1
    if-ge v2, p1, :cond_4
    move v3, v1
    :goto_2
    const/4 v4, 0x2
    if-ge v3, v4, :cond_2
    const/4 v4, 0x4
    add-int v5, v2, v3
    invoke-static {v4, v5}, LLoopFlagsNested;->mark(II)I
    move-result v4
    if-lt v4, p0, :cond_1
    move v0, v1
    goto :goto_3
    :cond_1
    add-int/lit8 v3, v3, 0x1
    goto :goto_2
    :cond_2
    :goto_3
    if-nez v0, :cond_3
    goto :goto_4
    :cond_3
    add-int/lit8 v2, v2, 0x1
    goto :goto_1
    :cond_4
    :goto_4
    const/16 p0, 0x8
    goto :goto_0
.end method

.method public static reverse(II)I
    .locals 4
    invoke-static {p0}, LLoopFlagsNested;->isBelow(I)Z
    move-result v0
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    if-ge v2, p1, :cond_2
    const/4 v3, 0x4
    invoke-static {v3, v2}, LLoopFlagsNested;->mark(II)I
    move-result v3
    if-lt v3, p0, :cond_0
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
    invoke-static {p0, v0}, LLoopFlagsNested;->mark(II)I
    move-result p0
    return p0
.end method

.method public static routed(II)I
    .locals 4
    invoke-static {p0}, LLoopFlagsNested;->isBelow(I)Z
    move-result v0
    const/4 v1, 0x1
    if-eq v0, v1, :cond_0
    const/16 p0, 0xc
    :goto_0
    invoke-static {p0, v0}, LLoopFlagsNested;->mark(II)I
    move-result p0
    return p0
    :cond_0
    const/4 v1, 0x0
    move v2, v1
    :goto_1
    if-ge v2, p1, :cond_3
    const/4 v3, 0x4
    invoke-static {v3, v2}, LLoopFlagsNested;->mark(II)I
    move-result v3
    if-ne v3, p0, :cond_1
    move v0, v1
    :cond_1
    if-nez v0, :cond_2
    goto :goto_2
    :cond_2
    add-int/lit8 v2, v2, 0x1
    goto :goto_1
    :cond_3
    :goto_2
    const/16 p0, 0x8
    goto :goto_0
.end method
