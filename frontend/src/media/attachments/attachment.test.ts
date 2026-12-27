import { strToU8, zipSync } from 'fflate'
import { describe, expect, it } from 'vitest'
import { encodeAttachments, limitAttachments, type QuestionAttachment } from './attachment'
import { readOfficeText } from './office_file'
import { readSheet } from './spreadsheet'
import { decodeText } from './text_file'

function pack(parts: Record<string, string>) {
  return zipSync(
    Object.fromEntries(Object.entries(parts).map(([name, xml]) => [name, strToU8(xml)])),
  )
}

describe('reading office files', () => {
  it('reads paragraphs of a document without deleted text', () => {
    const xml =
      '<w:p><w:r><w:t xml:space="preserve">Heat &amp; </w:t></w:r><w:del><w:delText>no</w:delText></w:del><w:t>work</w:t></w:p><w:p><w:t>&#233;nd</w:t></w:p>'
    expect(readOfficeText(pack({ 'word/document.xml': xml }))).toBe('Heat & work\nénd\n')
  })

  it('reads slides in their order', () => {
    const slide = (text: string) => `<a:p><a:r><a:t>${text}</a:t></a:r></a:p>`
    const parts = { 'ppt/slides/slide10.xml': slide('ten'), 'ppt/slides/slide2.xml': slide('two') }
    expect(readOfficeText(pack(parts))).toBe('two\n\n\nten\n')
  })

  it('reads the cells of a spreadsheet', () => {
    const parts = {
      'xl/sharedStrings.xml':
        '<sst><si><t>Name</t></si><si><r><t>Boi</t></r><r><t>ler</t></r></si></sst>',
      'xl/worksheets/sheet1.xml':
        '<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" s="1"/><c r="C1" t="s"><v>1</v></c></row><row r="2"><c r="A2"><v>42</v></c></row>',
    }
    expect(readOfficeText(pack(parts)).trim()).toBe('Name\t\tBoiler\n42')
  })

  it('keeps rows, columns and values in their place', () => {
    const parts = {
      'xl/sharedStrings.xml':
        '<x:sst><x:si/><x:si><x:t>東京</x:t><x:rPh><x:t>トウ</x:t></x:rPh></x:si></x:sst>',
      'xl/worksheets/sheet1.xml':
        '<x:row r="1"/><x:row r="2"><x:c r="C2" t="s"><x:v>1</x:v></x:c><x:c r="D2"><x:f>A1*2</x:f><x:v>8</x:v></x:c></x:row>',
    }
    expect(readOfficeText(pack(parts))).toBe('\t\t東京\t8')
  })

  it('reads the rows of an open document table', () => {
    const cell = (text: string) => `<table:table-cell><text:p>${text}</text:p></table:table-cell>`
    const xml = `<office:body><text:p>Ages</text:p><table:table><table:table-row>${cell('Name')}<table:table-cell table:number-columns-repeated="2"/>${cell('Age')}</table:table-row><table:table-row>${cell('Ann')}<table:table-cell table:number-columns-repeated="16000"/></table:table-row></table:table></office:body>`
    expect(readOfficeText(pack({ 'content.xml': xml }))).toBe('Ages\nName\t\t\tAge\nAnn\n')
  })

  it('reads equations and ignores tab stops', () => {
    const xml =
      '<w:p><w:pPr><w:tabs><w:tab w:val="left"/></w:tabs></w:pPr><m:oMath><m:r><m:t>a=b</m:t></m:r></m:oMath><w:tab/><w:t/></w:p>'
    expect(readOfficeText(pack({ 'word/document2.xml': xml }))).toBe('a=b\t\n')
  })

  it('reads many empty rows quickly', () => {
    const start = performance.now()
    expect(readSheet('<row r="1" spans="1:2"/>'.repeat(200_000), [])).toBe('')
    expect(performance.now() - start).toBeLessThan(2_000)
  })

  it('refuses a file that is no archive', () => {
    expect(() => readOfficeText(strToU8('plain'))).toThrow('cannot be read')
  })
})

describe('reading text files', () => {
  it('recognizes common encodings and refuses other files', () => {
    expect(decodeText(strToU8('né'))).toBe('né')
    expect(decodeText(new Uint8Array([0x6e, 0xe9]))).toBe('né')
    expect(decodeText(new Uint8Array([0xff, 0xfe, 0x6e, 0x00]))).toBe('n')
    expect(() => decodeText(new Uint8Array([1, 0, 2]))).toThrow('cannot be read')
  })
})

describe('limiting attachments', () => {
  it('keeps four images and four files', () => {
    const images = [1, 2, 3, 4, 5].map((id): QuestionAttachment => ({
      id: `image${id}`,
      name: '',
      content: { kind: 'image', dataUrl: 'data:image/jpeg;base64,AA' },
    }))
    const file: QuestionAttachment = {
      id: 'file',
      name: 'a.txt',
      content: { kind: 'file', text: 'a' },
    }
    const { attachments, problem } = limitAttachments([...images, file])
    expect(problem).toBe('Add at most 4 images')
    expect(encodeAttachments(attachments)).toEqual({
      images: ['AA', 'AA', 'AA', 'AA'],
      files: [{ name: 'a.txt', text: 'a' }],
    })
  })
})
