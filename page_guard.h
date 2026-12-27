// Only accept the uncompressed, unencrypted M0/M1 subset.
static bool page_accepted;
static int checked_page(t_superblock* s) {
    if (s->mode || !s->origsize || s->datasize > 351000 ||
        s->origsize > s->datasize || s->datasize != ((s->origsize+15)&~15UL) ||
        !s->pagesize || s->pagesize > MAXSIZE || s->pagesize % NDATA ||
        !s->page || s->page > 2 || (s->page-1)*s->pagesize >= s->datasize)
        return -1;
    const auto& f = fproc[0];
    if (f.busy && (f.filecrc != s->filecrc || f.pagesize != s->pagesize))
        return -1;
    int slot = Startnextpage(s);
    page_accepted = (slot == 0);
    return page_accepted ? slot : -1;
}
#define Startnextpage checked_page
