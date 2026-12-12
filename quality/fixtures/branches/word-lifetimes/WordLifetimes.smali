.class public final LWordLifetimes;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static entries(II)I
    .locals 2
    add-int/lit8 v0, p0, 0x2
    and-int/lit8 v1, p0, 0x3
    packed-switch v1, :pswitch_data_0
    sub-int/2addr p0, p1
    goto :goto_0
    :pswitch_0
    add-int/2addr p1, p0
    goto :goto_0
    :pswitch_1
    const/16 v1, 0x8
    invoke-static {v1, p1}, LWordLifetimes;->mark(II)I
    move-result v1
    add-int/2addr p0, v1
    :goto_0
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
    nop
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_1
        :pswitch_0
    .end packed-switch
.end method

.method public static carried(II)I
    .locals 4
    const/4 v0, 0x0
    move v1, v0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_0
    sub-int/2addr p1, p0
    const/4 v2, 0x5
    invoke-static {v2, p0}, LWordLifetimes;->mark(II)I
    move-result v2
    const/4 v3, 0x6
    invoke-static {v3, v2}, LWordLifetimes;->mark(II)I
    move-result v2
    add-int/2addr p0, v2
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_0
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method

.method public static swap(II)I
    .locals 2
    and-int/lit8 v0, p0, 0x3
    packed-switch v0, :pswitch_data_0
    not-int p0, p1
    goto :goto_0
    :pswitch_0
    const/4 v0, 0x7
    invoke-static {v0, p0}, LWordLifetimes;->mark(II)I
    move-result p0
    const/16 v0, 0x8
    invoke-static {v0, p0}, LWordLifetimes;->mark(II)I
    move-result p0
    add-int/2addr p0, p1
    goto :goto_0
    :pswitch_1
    const/4 p0, 0x5
    const/4 v0, 0x1
    invoke-static {p0, v0}, LWordLifetimes;->mark(II)I
    move-result p0
    add-int/2addr p0, p1
    move v1, p1
    move p1, p0
    move p0, v1
    :goto_0
    const/4 v0, 0x3
    invoke-static {v0, p1}, LWordLifetimes;->mark(II)I
    move-result p1
    const/4 v0, 0x4
    invoke-static {v0, p0}, LWordLifetimes;->mark(II)I
    move-result p0
    add-int/2addr p1, p0
    return p1
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_1
        :pswitch_0
    .end packed-switch
.end method

.method public static words(II)I
    .locals 2
    xor-int v0, p0, p1
    const/4 v1, 0x3
    if-lt p0, v1, :cond_0
    const/4 v0, 0x1
    goto :goto_0
    :cond_0
    const/4 p0, 0x0
    :goto_0
    xor-int/2addr v0, v0
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method

.method public static implied(II)I
    .locals 2
    and-int/lit8 v0, p1, 0x3
    const/4 v1, 0x3
    packed-switch v0, :pswitch_data_0
    const/16 v0, 0xd
    invoke-static {v0, p0}, LWordLifetimes;->mark(II)I
    move-result p0
    :goto_0
    move v0, p1
    goto :goto_2
    :pswitch_0
    if-ne p0, p1, :cond_1
    const/16 v0, 0x8
    invoke-static {v0, v1}, LWordLifetimes;->mark(II)I
    move-result v0
    if-gtz v0, :cond_1
    if-eq p0, p1, :cond_0
    const/16 v0, 0x9
    invoke-static {v0, v1}, LWordLifetimes;->mark(II)I
    move-result v0
    goto :goto_1
    :cond_0
    move v0, p0
    goto :goto_1
    :cond_1
    const/16 v0, 0xa
    invoke-static {v0, p1}, LWordLifetimes;->mark(II)I
    move-result v0
    :goto_1
    xor-int/2addr p0, v0
    goto :goto_0
    :pswitch_1
    const/4 v0, 0x7
    invoke-static {v0, p1}, LWordLifetimes;->mark(II)I
    move-result v0
    xor-int/2addr v0, p1
    :goto_2
    if-le p1, v0, :cond_2
    const/4 p1, 0x2
    const/4 v0, 0x1
    invoke-static {p1, v0}, LWordLifetimes;->mark(II)I
    move-result p1
    invoke-static {v1, p0}, LWordLifetimes;->mark(II)I
    move-result p0
    add-int/2addr p1, p0
    goto :goto_3
    :cond_2
    const/4 p1, 0x4
    invoke-static {p1, p0}, LWordLifetimes;->mark(II)I
    move-result p1
    :goto_3
    return p1
    nop
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_1
        :pswitch_0
    .end packed-switch
.end method

.method public static oneTest(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    const/4 v1, 0x7
    const/4 v2, -0x1
    invoke-static {v1, v2}, LWordLifetimes;->mark(II)I
    move-result v1
    neg-int v1, v1
    const/16 v2, 0x8
    invoke-static {v2, p0}, LWordLifetimes;->mark(II)I
    move-result v2
    add-int/2addr v1, v2
    add-int/2addr p0, v1
    if-ne p0, v0, :cond_0
    const/16 p0, 0x9
    const/4 v0, 0x3
    goto :goto_0
    :cond_0
    const/16 p0, 0xa
    const/4 v0, 0x0
    :goto_0
    invoke-static {p0, v0}, LWordLifetimes;->mark(II)I
    const/16 p0, 0xb
    invoke-static {p0, p1}, LWordLifetimes;->mark(II)I
    const/4 p0, 0x4
    const/4 p1, 0x1
    invoke-static {p0, p1}, LWordLifetimes;->mark(II)I
    move-result p0
    return p0
.end method
