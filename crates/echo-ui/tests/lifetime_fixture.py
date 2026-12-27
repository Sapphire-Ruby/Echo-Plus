"""Create a new isolated test dataset for the ignored lifetime_flow UI test."""
import datetime as dt
from pathlib import Path
import os, re, sqlite3
root = Path(os.environ["ECHO_DATA_DIR"]).resolve()
root.mkdir(parents=True, exist_ok=False)
sql = (Path(__file__).resolve().parents[2] / 'echo-core/src/db.rs').read_text('utf-8')
c = sqlite3.connect(root / 'echo.db')
c.executescript("CREATE TABLE meta(key TEXT PRIMARY KEY,value TEXT); INSERT INTO meta VALUES('schema_version','3');")
for m in re.findall(r'r#"(.*?)"#',sql.split('const MIGRATIONS:')[1].split('];')[0],re.S):
    c.executescript(m)
first=dt.datetime.now().replace(hour=10,minute=0,second=0,microsecond=0)-dt.timedelta(days=151)
for idx,name in enumerate(['Studio','Studio','浏览器','音乐','笔记','文件管理器','不计入统计'],1):
    c.execute('insert into app(id,exe_path,exe_name,display_name,first_seen,excluded) values(?,?,?,?,?,?)',
              (idx,f'C:\\Demo{idx}\\{name}.exe',name+'.exe',name,int(first.timestamp()),int(idx==7)))
for i in range(20):
    t=int((first+dt.timedelta(days=i*7,minutes=(i%3)*30)).timestamp())
    c.execute('insert into focus_span values(?,?,?)',(1+i//10,t,t+5400))
    c.execute('insert into focus_span values(?,?,?)',(7,t+6000,t+16000))
for i in range(151):
    t=int((first+dt.timedelta(days=i,hours=5)).timestamp())
    c.execute('insert into focus_span values(?,?,?)',(3+i%4,t,t+600*(1+(i%7))))
# Include a previous year with distinct totals to catch a stale anchor in All.
for months_ago, count in [(12, 3721), (0, 28316)]:
    when=dt.datetime.now().replace(month=1, day=1, hour=12, minute=0, second=0, microsecond=0)
    if months_ago:
        when=when.replace(year=when.year-1,month=12,day=10)
    else:
        when=dt.datetime.now().replace(hour=12,minute=0,second=0,microsecond=0)-dt.timedelta(days=1)
        if when.year!=dt.datetime.now().year:
            when+=dt.timedelta(days=1)
    t=int(when.timestamp())
    c.execute('insert into input_minute values(?,?,?,?,?,?,?,?)',(t,1,count,1280,179,26,448,22462))
    key_counts=[(32,14),(65,10),(83,9),(68,6),(87,4),(69,4),(70,5),(84,5),(72,5),(74,7),(75,6),(82,4),(78,5),(73,6),(13,4),(8,3),(16,3)]
    rest=count
    for key,portion in key_counts:
        n=count*portion//100
        rest-=n
        c.execute('insert into key_hour values(?,?,?)',(t,key,n))
    c.execute('insert into key_hour values(?,?,?)',(t,79,rest))
    for combo,n in [('Ctrl+C',139),('Ctrl+V',123),('Ctrl+S',82),('Alt+Tab',71)]:
        c.execute('insert into shortcut_day values(?,?,?)',(when.date().isoformat(),combo,n))
c.commit()
c.close()
(root/'fixture-ok').touch()

